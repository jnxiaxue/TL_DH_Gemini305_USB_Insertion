# 脚本入口 shebang，指定用 Python 3 解释器运行。
#!/usr/bin/env python3
# 模块说明，概括此文件的夹爪控制用途。
"""大寰 PGEA 夹爪的 RS-485 Modbus-RTU 控制程序。"""

# 导入 argparse，用于处理命令行参数和子命令。
import argparse
# 导入 math，用于检查超时参数是否是有限数。
import math
# 导入 struct，用于打包 Modbus 帧和解包寄存器值。
import struct
# 导入 sys，用于写错误信息和返回进程退出码。
import sys
# 导入 time，用于通信等待、轮询和超时控制。
import time
# 导入 dataclass，便于保存夹爪状态反馈。
from dataclasses import dataclass

# 导入 pyserial，通过 USB 转 RS-485 串口与夹爪通信。
import serial


# 寄存器 0x0100，写入 1 可按已保存行程执行单向回零。
REG_INITIALIZE = 0x0100
# 寄存器 0x0101，用于设置夹持力百分比。
REG_FORCE = 0x0101
# 寄存器 0x0103，用于设置目标位置，0 全闭、1000 全开。
REG_TARGET_POSITION = 0x0103
# 寄存器 0x0104，用于设置运动速度百分比。
REG_SPEED = 0x0104
# 寄存器 0x0200，是连续读取状态反馈的起始地址。
REG_STATUS = 0x0200

# 初始化状态码 0，表示尚未初始化。
UNINITIALIZED = 0
# 初始化状态码 1，表示初始化完成。
READY = 1
# 初始化状态码 2，表示正在初始化。
INITIALIZING = 2
# 初始化反馈 0xFFFF 表示行程标定异常。
CALIBRATION_ERROR = 0xFFFF
# 夹持状态码 0，表示夹爪运动中。
MOVING = 0
# 夹持状态码 1，表示到达位置且未检测到物体。
AT_POSITION = 1
# 夹持状态码 2，表示检测到夹住物体。
HOLDING = 2
# 夹持状态码 3，表示物体掉落。
DROPPED = 3

# 把初始化状态数字翻译成终端显示的中文。
INIT_STATES = {
    UNINITIALIZED: "未初始化",
    READY: "已初始化",
    INITIALIZING: "初始化中",
    CALIBRATION_ERROR: "行程标定异常",
}
# 把夹持状态数字翻译成终端显示的中文。
GRIP_STATES = {
    MOVING: "运动中",
    AT_POSITION: "到达位置，未检测到物体",
    HOLDING: "夹住物体",
    DROPPED: "物体掉落",
    0xFFFF: "初始化未完成",
}
# 把常见报警代码翻译成中文，代码含义来自手册报警表。
ALARM_NAMES = {
    1: "欠压",
    2: "过压",
    3: "过流",
    4: "过热",
    5: "电机断线",
    8: "过载",
    11: "过速",
    15: "启动异常",
    32: "磁编异常",
}

# 每次轮询动作反馈前等待 50 毫秒。
POLL_INTERVAL = 0.05
# 实际位置与目标位置允许有 2‰ 偏差。
POSITION_TOLERANCE = 2  # 千分比位置单位
# 单次 Modbus 请求等待响应最多 0.5 秒。
RESPONSE_TIMEOUT = 0.5


# 定义夹爪操作异常类型，供通信和反馈错误使用。
class GripperError(Exception):
    # 异常类型的简短说明。
    """通信失败或夹爪反馈异常。"""


# 自动生成状态对象构造方法，并禁止状态值被意外修改。
@dataclass(frozen=True)
# 保存一组夹爪状态反馈。
class Status:
    # 寄存器 0x0200 返回的初始化状态。
    initialization: int
    # 寄存器 0x0201 返回的夹持状态。
    grip: int
    # 寄存器 0x0202 返回的实时位置，单位为千分比。
    position: int
    # 寄存器 0x0205 返回的报警代码。
    alarm: int

    # 定义状态对象转换成可读文本时的格式。
    def __str__(self):
        # 查找初始化状态名称，未知值则显示十六进制原码。
        init = INIT_STATES.get(self.initialization, f"未知 0x{self.initialization:04X}")
        # 查找夹持状态名称，未知值则显示十六进制原码。
        grip = GRIP_STATES.get(self.grip, f"未知 0x{self.grip:04X}")
        # 查找报警名称，报警值为零时显示“无”。
        alarm = ALARM_NAMES.get(self.alarm, "未知报警") if self.alarm else "无"
        # 将状态信息拼成一行，方便终端查看。
        return (
            # 先输出初始化状态和夹持状态。
            f"初始化 {init} | 夹持 {grip} | "
            # 接着输出实时位置与报警代码。
            f"实际位置 {self.position}‰ | 报警 0x{self.alarm:04X} {alarm}"
        )


# 计算 Modbus RTU 使用的 CRC-16 校验值。
def crc16(data):
    # 按 Modbus 规定将 CRC 初始值设为 0xFFFF。
    crc = 0xFFFF
    # 逐个处理帧数据中的字节。
    for byte in data:
        # 把当前字节与 CRC 的低位进行异或。
        crc ^= byte
        # 每个数据字节逐位计算 8 次。
        for _ in range(8):
            # 最低位为 1 时右移并异或多项式 0xA001。
            crc = (crc >> 1) ^ 0xA001 if crc & 1 else crc >> 1
    # 按 Modbus 线序输出 CRC，低字节在前。
    return crc.to_bytes(2, "little")


# 检查传入的数值是否是整数且处于允许范围。
def check_range(name, value, low, high):
    # 同时拒绝越界值以及布尔值等非普通整数。
    if type(value) is not int or not low <= value <= high:
        # 参数不合法时说明参数名和允许范围。
        raise ValueError(f"{name}必须为 {low}～{high} 的整数")


# 封装串口设置、Modbus 请求和夹爪动作。
class Gripper:
    # 类用途说明。
    """在一个串口连接上顺序读取状态、回零和移动。"""

    # 创建连接，设备地址默认 1，串口参数默认 115200 8N1。
    def __init__(self, port, *, unit=1, baudrate=115200, parity="N", stopbits=1):
        # 确认 Modbus 从站地址在 1 到 247 之间。
        check_range("设备地址", unit, 1, 247)
        # 保存从站地址，后续请求帧会使用它。
        self.unit = unit
        # 创建并打开串口连接。
        self.serial = serial.Serial(
            # 指定设备路径、波特率、8 位数据位和校验设置。
            port, baudrate, bytesize=serial.EIGHTBITS, parity=parity,
            # 配置停止位、读超时和写超时。
            stopbits=stopbits, timeout=RESPONSE_TIMEOUT, write_timeout=RESPONSE_TIMEOUT,
            # 请求独占串口，避免被多个控制程序同时使用。
            exclusive=True,
        )
        # 计算串口传输一个字符所需的位数。
        bits_per_char = 1 + 8 + (parity != "N") + stopbits
        # 计算 Modbus 请求之间需要留出的静默间隔。
        self.frame_gap = 0.00175 if baudrate > 19200 else 3.5 * bits_per_char / baudrate
        # 初始化下一次请求的最早发送时间。
        self.next_request_at = 0.0

    # 启用 with 语句管理串口对象。
    def __enter__(self):
        # 将当前夹爪对象交给 with 语句中的变量。
        return self

    # 离开 with 代码块时执行清理。
    def __exit__(self, *_):
        # 关闭串口并释放设备。
        self.serial.close()

    # 定义带有总截止时间的精确读取方法。
    def _read_exactly(self, size, deadline):
        # 用剩余时间更新串口读取超时。
        self.serial.timeout = max(0.0, deadline - time.monotonic())
        # 从串口读取所需字节。
        data = self.serial.read(size)
        # 如果收到的字节数不够，按通信超时处理。
        if len(data) != size:
            # 提示检查供电、接线和通信参数。
            raise GripperError("等待 Modbus 响应超时，请检查供电、RS-485 接线和串口参数")
        # 返回完整响应片段。
        return data

    # 构造并发送单条 Modbus 03 读或 06 写请求。
    def _request(self, function, register, value):
        # 按大端格式打包从站地址、功能码、寄存器地址和值。
        request = struct.pack(">BBHH", self.unit, function, register, value)
        # 计算距离允许发送下一帧还需要等待的时间。
        delay = self.next_request_at - time.monotonic()
        # 仅在帧间隔尚未满足时执行等待。
        if delay > 0:
            # 等待至符合 RTU 帧间静默时间。
            time.sleep(delay)

        # 开始处理本次通信，即使出错也会更新时间间隔。
        try:
            # 清除旧输入数据，防止残留字节被当作新响应。
            self.serial.reset_input_buffer()
            # 在请求末尾加 CRC 校验并写入串口。
            self.serial.write(request + crc16(request))
            # 设置接收响应的最终截止时刻。
            deadline = time.monotonic() + RESPONSE_TIMEOUT
            # 先接收包含地址和功能码的帧头。
            header = self._read_exactly(2, deadline)
            # 确认响应来自当前请求的从站地址。
            if header[0] != self.unit:
                # 地址不符时报告收到响应的设备地址。
                raise GripperError(f"收到其他设备的响应，设备地址为 {header[0]}")

            # 识别 Modbus 异常响应，功能码最高位置 1。
            if header[1] == (function | 0x80):
                # 异常帧剩余部分包含异常码和 CRC。
                response = header + self._read_exactly(3, deadline)
            # 检查正常响应功能码是否与请求一致。
            elif header[1] != function:
                # 功能码不一致时报告响应值。
                raise GripperError(f"响应功能码不匹配，收到 0x{header[1]:02X}")
            # 对 0x03 读寄存器响应按字节数解析。
            elif function == 0x03:
                # 读取响应中寄存器数据的字节数。
                byte_count = self._read_exactly(1, deadline)
                # 确认字节数等于请求寄存器数量的两倍。
                if byte_count[0] != 2 * value:
                    # 响应数据长度不符时中止读取并提示问题地址。
                    raise GripperError(f"寄存器 0x{register:04X} 的响应字节数不匹配")
                # 继续接收寄存器数据和 CRC 两个字节。
                response = header + byte_count + self._read_exactly(byte_count[0] + 2, deadline)
            # 其他当前支持的请求是 0x06 单寄存器写入。
            else:
                # 读取写入回显剩余的六个字节。
                response = header + self._read_exactly(6, deadline)

            # 重新计算完整响应的 CRC 并与帧尾对比。
            if crc16(response[:-2]) != response[-2:]:
                # 校验失败表示响应无效。
                raise GripperError("Modbus 响应 CRC 校验失败")
            # 检查响应功能码是否为异常功能码。
            if response[1] & 0x80:
                # 准备构造夹爪返回 Modbus 异常时的说明。
                raise GripperError(
                    # 说明被拒绝的功能码和寄存器地址。
                    f"夹爪拒绝功能码 0x{function:02X} 对寄存器 0x{register:04X} 的请求"
                    # 附上夹爪返回的异常代码。
                    f"，异常码 0x{response[2]:02X}"
                # 结束异常信息的拼接。
                )
            # 确认 0x06 写响应回显了原请求内容。
            if function == 0x06 and response[:-2] != request:
                # 写入回显不同则不能确认寄存器写入结果。
                raise GripperError(f"寄存器 0x{register:04X} 的写入回显不匹配")
            # 剥离帧头、字节数字段和 CRC，返回数据区。
            return response[3:-2]
        # 无论请求成功或失败，都执行帧间隔记录。
        finally:
            # 安排下一次发送的最早时间。
            self.next_request_at = time.monotonic() + self.frame_gap

    # 读取一组初始化、夹持、位置和报警状态。
    def status(self):
        # 说明状态读取范围是寄存器 0x0200 至 0x0205。
        """读取 0x0200 至 0x0205 的初始化、夹持、位置和报警反馈。"""
        # 用功能码 0x03 连续读取六个 16 位寄存器。
        data = self._request(0x03, REG_STATUS, 6)
        # 解包六个大端寄存器，未使用的速度和电流丢弃。
        initialization, grip, position, _, _, alarm = struct.unpack(">6H", data)
        # 返回当前关心的四项反馈。
        return Status(initialization, grip, position, alarm)

    # 声明下面的状态检查不需要访问实例字段。
    @staticmethod
    # 检查状态是否包含报警或行程标定异常。
    def _check_status(status):
        # 非零报警或标定错误均进入异常分支。
        if status.alarm or status.initialization == CALIBRATION_ERROR:
            # 抛出完整状态文本，避免继续执行动作。
            raise GripperError(str(status))

    # 声明下面的等待方法为静态方法。
    @staticmethod
    # 等待反馈轮询，同时检查整个操作的截止时间。
    def _wait_for_feedback(deadline, message, status):
        # 计算距离截止时间的剩余秒数。
        remaining = deadline - time.monotonic()
        # 剩余时间耗尽时报告操作超时。
        if remaining <= 0:
            # 附上最近一次收到的反馈方便排查。
            raise GripperError(f"{message}。最后反馈为 {status}")
        # 最多等待一个轮询间隔且不超过剩余时间。
        time.sleep(min(POLL_INTERVAL, remaining))

    # 需要时启动单向回零并等待夹爪完成初始化。
    def initialize(self, *, timeout=5.0):
        # 方法说明。
        """在需要时执行单向回零，等待初始化成功。"""
        # 先读取夹爪已有的初始化状态。
        status = self.status()
        # 检查报警和行程标定错误。
        self._check_status(status)
        # 已经就绪时不重复发送初始化指令。
        if status.initialization == READY:
            # 立即返回已就绪的状态。
            return status
        # 只有未初始化时才需要发起回零。
        if status.initialization == UNINITIALIZED:
            # 写寄存器 0x0100 的值 1，使用之前保存的行程单向回零。
            self._request(0x06, REG_INITIALIZE, 1)
        # 初始化中就继续等待，其他值不认识则停止。
        elif status.initialization != INITIALIZING:
            # 报告夹爪无法处理的初始化状态。
            raise GripperError(str(status))

        # 设置初始化整体等待超时。
        deadline = time.monotonic() + timeout
        # 开始循环查询直到初始化成功或超时。
        while True:
            # 等待一个轮询间隔并检查是否超时。
            self._wait_for_feedback(deadline, "初始化超时", status)
            # 重新读取初始化反馈。
            status = self.status()
            # 每轮都检查报警和行程标定错误。
            self._check_status(status)
            # 识别初始化成功的状态码。
            if status.initialization == READY:
                # 初始化成功后返回最后反馈。
                return status

    # 移动到指定位置，并等待动作反馈。
    def move(self, position, *, force=None, speed=None, timeout=5.0):
        # 方法用途说明。
        """移动到指定位置，返回到位或夹住物体的反馈。"""
        # 验证目标位置处于 0 到 1000‰。
        check_range("位置", position, 0, 1000)
        # 只有调用者传入夹持力时才更新配置。
        if force is not None:
            # 验证夹持力处于 20 到 100 百分比。
            check_range("夹持力", force, 20, 100)
        # 只有调用者传入速度时才更新配置。
        if speed is not None:
            # 验证速度处于 1 到 100 百分比。
            check_range("速度", speed, 1, 100)

        # 记录动作开始前的反馈，后续用于判断状态是否更新。
        before = self.status()
        # 先检查报警和标定异常。
        self._check_status(before)
        # 确认初始化成功后才能运动。
        if before.initialization != READY:
            # 未就绪时提示先调用 init 并显示当前状态。
            raise GripperError(f"夹爪尚未就绪，请先执行 init。{before}")

        # 准备标记是否重复请求夹爪当前目标位置。
        already_targeting_position = False
        # 如果当前夹爪已报告夹住物体，额外读取原目标。
        if before.grip == HOLDING:
            # 从寄存器 0x0103 读取之前设定的目标位置。
            target = self._request(0x03, REG_TARGET_POSITION, 1)
            # 判断之前目标是否与本次目标相同。
            already_targeting_position = int.from_bytes(target, "big") == position
        # 仅当用户指定夹持力时发送力值写入。
        if force is not None:
            # 用功能码 0x06 写入夹持力寄存器。
            self._request(0x06, REG_FORCE, force)
        # 仅当用户指定速度时发送速度写入。
        if speed is not None:
            # 用功能码 0x06 写入速度寄存器。
            self._request(0x06, REG_SPEED, speed)
        # 写入目标位置，这条命令会触发夹爪运动。
        self._request(0x06, REG_TARGET_POSITION, position)

        # 设置本次运动反馈等待的最终截止时间。
        deadline = time.monotonic() + timeout
        # 用动作前的反馈初始化最近状态。
        status = before
        # 记录是否收到过与动作前不同的反馈。
        feedback_changed = False
        # 轮询直到到位、夹住、掉落或超时。
        while True:
            # 等候一轮并在超时时报告当前状态。
            self._wait_for_feedback(deadline, f"等待位置 {position}‰ 的动作结果超时", status)
            # 读取动作期间的最新反馈。
            status = self.status()
            # 每轮都检查报警。
            self._check_status(status)
            # 动作过程中如果失去初始化状态就停止等待。
            if status.initialization != READY:
                # 附加实时反馈说明状态异常。
                raise GripperError(f"动作期间失去初始化状态。{status}")
            # 累计标记夹持状态或实际位置是否变化。
            feedback_changed = feedback_changed or (status.grip, status.position) != (before.grip, before.position)
            # 夹持状态到位且位置落在允许误差内时成功。
            if status.grip == AT_POSITION and abs(status.position - position) <= POSITION_TOLERANCE:
                # 返回已到位的状态。
                return status
            # 反馈更新后检测到夹住物体时认为动作有结果。
            if status.grip == HOLDING and (feedback_changed or already_targeting_position):
                # 返回已夹持反馈。
                return status
            # 反馈变化后出现掉落状态则报告错误。
            if status.grip == DROPPED and feedback_changed:
                # 输出物体掉落时的实时位置和状态。
                raise GripperError(f"动作期间检测到物体掉落。{status}")


# 构造 argparse 整数参数的范围解析函数。
def bounded_integer(name, low, high):
    # 定义命令行字符串转换为整数的内部函数。
    def parse(value):
        # 转换和范围校验都放在异常捕获内。
        try:
            # 把字符串解析成 Python 整数。
            number = int(value)
            # 确认整数符合该选项的允许范围。
            check_range(name, number, low, high)
        # 捕获非法整数或范围校验失败。
        except ValueError:
            # 转成 argparse 友好的中文错误并隐藏实现细节。
            raise argparse.ArgumentTypeError(f"{name}必须为 {low}～{high} 的整数") from None
        # 返回已经校验过的整数参数值。
        return number

    # 把内部解析函数交给 argparse。
    return parse


# 校验超时参数是否为有限的正秒数。
def positive_seconds(value):
    # 处理数字字符串转换。
    try:
        # 将命令行参数转成浮点秒数。
        seconds = float(value)
    # 捕获无法转成浮点数的输入。
    except ValueError:
        # 让无效输入进入统一的范围报错分支。
        seconds = 0.0
    # 拒绝 NaN、正负无穷和零或负数。
    if not math.isfinite(seconds) or seconds <= 0:
        # 告知用户超时值必须为有限正数。
        raise argparse.ArgumentTypeError("超时秒数必须为有限正数")
    # 返回通过校验的秒数。
    return seconds


# 主函数负责解析命令并运行对应操作。
def main():
    # 创建命令行解析器并使用模块说明作为帮助简介。
    parser = argparse.ArgumentParser(description=__doc__)
    # 串口路径是必填参数。
    parser.add_argument("--port", required=True, help="串口设备，例如 /dev/ttyACM0")
    # 设置从站地址，默认值是手册给出的 1。
    parser.add_argument("--id", type=bounded_integer("设备地址", 1, 247), default=1, help="设备地址，默认 1")
    # 定义可选的波特率参数。
    parser.add_argument(
        # 仅接受手册中列出的波特率。
        "--baud", type=int, choices=(4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600),
        # 使用手册默认波特率 115200。
        default=115200, help="波特率，默认 115200",
    )
    # 设置校验位，默认 N 表示无校验。
    parser.add_argument("--parity", choices=("N", "E", "O"), default="N", help="校验位，默认 N")
    # 设置停止位，默认一位。
    parser.add_argument("--stopbits", type=int, choices=(1, 2), default=1, help="停止位，默认 1")
    # 设置初始化和运动等待反馈的超时秒数。
    parser.add_argument("--timeout", type=positive_seconds, default=5.0, help="动作反馈的等待秒数，默认 5")

    # 创建 status、init、move、open、close 子命令解析器。
    commands = parser.add_subparsers(dest="command", required=True)
    # 注册只读状态查询命令。
    commands.add_parser("status", help="只读查询夹爪状态")
    # 注册按需执行单向回零的命令。
    commands.add_parser("init", help="按需单向回零并等待初始化完成")
    # 循环定义三种运动子命令。
    for name, help_text in (
        # move 由调用者指定目标位置。
        ("move", "移动到指定位置"),
        # open 将夹爪移动到全开位置 1000‰。
        ("open", "移动到全开位置 1000‰"),
        # close 将夹爪移动到全闭位置 0‰。
        ("close", "移动到全闭位置 0‰"),
    # 结束三种命令说明元组。
    ):
        # 按当前名称创建对应的子命令。
        command = commands.add_parser(name, help=help_text)
        # move 命令需要一个位置参数。
        if name == "move":
            # 将 move 位置限制为 0 到 1000‰。
            command.add_argument("position", type=bounded_integer("位置", 0, 1000), help="位置 0～1000‰")
        # open 和 close 使用预设位置，无需位置参数。
        else:
            # 分别把 open 设为 1000‰、close 设为 0‰。
            command.set_defaults(position=1000 if name == "open" else 0)
        # 可选夹持力参数范围为 20 到 100%。
        command.add_argument("--force", type=bounded_integer("夹持力", 20, 100), help="夹持力设定 20～100%%")
        # 可选速度参数范围为 1 到 100%。
        command.add_argument("--speed", type=bounded_integer("速度", 1, 100), help="速度设定 1～100%%")
    # 完成命令行参数解析。
    args = parser.parse_args()

    # 捕获夹爪通信异常和用户键盘中断。
    try:
        # 用上下文管理器打开串口并确保退出时关闭。
        with Gripper(
            # 把命令行中的串口和 Modbus 参数传给 Gripper。
            args.port, unit=args.id, baudrate=args.baud, parity=args.parity, stopbits=args.stopbits,
        # 进入串口连接上下文，将对象命名为 gripper。
        ) as gripper:
            # status 子命令只执行反馈读取。
            if args.command == "status":
                # 将夹爪当前反馈保存为最终结果。
                result = gripper.status()
            # init 子命令执行必要的回零并等待结果。
            elif args.command == "init":
                # 把命令行超时值传给初始化逻辑。
                result = gripper.initialize(timeout=args.timeout)
            # move、open、close 子命令均调用移动方法。
            else:
                # 用目标位置、可选力值速度和超时执行移动。
                result = gripper.move(args.position, force=args.force, speed=args.speed, timeout=args.timeout)
                # open 命令要求最终反馈确实为到位状态。
                if args.command == "open" and result.grip != AT_POSITION:
                    # 如果张开遇阻或夹住物体，就提示未全开。
                    raise GripperError(f"张开未到位。{result}")
            # 输出最终状态。
            print(result)
    # 捕获夹爪反馈异常以及 pyserial 串口异常。
    except (GripperError, serial.SerialException) as exc:
        # 将操作失败原因写到标准错误输出。
        print(f"夹爪操作失败：{exc}", file=sys.stderr)
        # 用退出码 1 表示控制失败。
        return 1
    # 处理用户按 Ctrl+C 中断。
    except KeyboardInterrupt:
        # 返回通用的键盘中断退出码 130。
        return 130
    # 正常完成时返回退出码 0。
    return 0


# 只有直接运行文件时才启动主流程，导入模块不会运动。
if __name__ == "__main__":
    # 执行 main 并把返回值作为进程退出码。
    sys.exit(main())
