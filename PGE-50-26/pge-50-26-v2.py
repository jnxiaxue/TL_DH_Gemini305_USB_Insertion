#!/usr/bin/env python3
"""PGEA-50-26 调试上位机。运行 python3 pge-50-26-v2.py 打开窗口。"""

import json
import struct
import time
import tkinter as tk
from concurrent.futures import ThreadPoolExecutor
from dataclasses import asdict, dataclass
from importlib import import_module
from pathlib import Path
from queue import Empty, SimpleQueue
from tempfile import NamedTemporaryFile
from tkinter import font as tkfont, ttk

from serial import SerialException
from serial.tools import list_ports


# 原脚本文件名含连字符，按模块名加载以复用串口协议、初始化和动作判断。
cli = import_module("pge-50-26")
SETTINGS_FILE = Path(__file__).resolve().with_name("pge-50-26-settings.json")
BAUD_RATES = (4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600)
POLL_SECONDS = 0.35

BACKGROUND = "#eef2f7"
WHITE = "#ffffff"
INK = "#152239"
MUTED = "#4a5e77"
BORDER = "#dce4ee"
ACCENT = "#1859c0"
GREEN = "#08724e"
RED = "#ae3138"


@dataclass(frozen=True)
class Connection:
    port: str = ""
    unit: int = 1
    baudrate: int = 115200
    parity: str = "N"
    stopbits: int = 1

    def validate(self, require_port=False):
        if not isinstance(self.port, str) or (require_port and not self.port):
            raise ValueError("请选择或输入串口路径")
        cli.check_range("设备地址", self.unit, 1, 247)
        if type(self.baudrate) is not int or self.baudrate not in BAUD_RATES:
            raise ValueError("波特率设置无效")
        if self.parity not in ("N", "E", "O") or type(self.stopbits) is not int or self.stopbits not in (1, 2):
            raise ValueError("校验位或停止位设置无效")
        return self


@dataclass(frozen=True)
class Setpoints:
    position: int = 500
    force: int = 20
    speed: int = 20

    def validate(self):
        cli.check_range("目标位置", self.position, 0, 1000)
        cli.check_range("夹持力", self.force, 20, 100)
        cli.check_range("速度", self.speed, 1, 100)
        return self


@dataclass(frozen=True)
class Feedback:
    status: cli.Status
    speed: int
    current: int


def load_settings(path):
    if not path.exists():
        return Connection(), Setpoints()
    values = json.loads(path.read_text(encoding="utf-8"))
    return Connection(**values["connection"]).validate(), Setpoints(**values["setpoints"]).validate()


def save_settings(path, connection, setpoints):
    data = {"connection": asdict(connection), "setpoints": asdict(setpoints)}
    # 先写同目录临时文件，再替换旧文件，避免保存中断时留下半份配置。
    temp_path = None
    try:
        with NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent, delete=False) as temp:
            temp_path = Path(temp.name)
            json.dump(data, temp, ensure_ascii=False, indent=2)
            temp.write("\n")
        temp_path.replace(path)
    finally:
        if temp_path is not None:
            temp_path.unlink(missing_ok=True)


class DiagnosticGripper(cli.Gripper):
    """读取原控制流程未展示的实时速度、电流和设备设定。"""

    def __init__(self, connection, publish):
        super().__init__(**asdict(connection))
        self.publish = publish

    def read_feedback(self):
        # 手册第 7 节，0x0200～0x0205 分别为初始化、夹持、位置、速度、电流、报警。
        init, grip, position, speed, current, alarm = struct.unpack(
            ">HHHhhH", self._request(0x03, cli.REG_STATUS, 6)
        )
        return Feedback(cli.Status(init, grip, position, alarm), speed, current)

    def status(self):
        # 原版 initialize() 和 move() 会轮询此方法，界面可以同步看到动作过程。
        feedback = self.read_feedback()
        self.publish(feedback)
        return feedback.status

    def read_setpoints(self):
        force = int.from_bytes(self._request(0x03, cli.REG_FORCE, 1), "big")
        position, speed = struct.unpack(">HH", self._request(0x03, cli.REG_TARGET_POSITION, 2))
        return Setpoints(position, force, speed)

    def apply_force_speed(self, setpoints):
        setpoints.validate()
        status = self.status()
        self._check_status(status)
        if status.initialization == cli.INITIALIZING or status.grip == cli.MOVING:
            raise cli.GripperError("请等夹爪结束当前动作后再设置力和速度")
        self._request(0x06, cli.REG_FORCE, setpoints.force)
        self._request(0x06, cli.REG_SPEED, setpoints.speed)
        actual = self.read_setpoints()
        if (actual.force, actual.speed) != (setpoints.force, setpoints.speed):
            raise cli.GripperError(f"设备回读为夹持力 {actual.force}%、速度 {actual.speed}%，与写入值不同")


class Session:
    """串口由单一后台线程持有，所有帧按顺序收发。"""

    def __init__(self, publish):
        self.device = None
        self.publish = publish

    def connect(self, connection):
        device = DiagnosticGripper(connection, self.publish)
        try:
            snapshot = device.read_feedback(), device.read_setpoints()
        except Exception:
            device.serial.close()
            raise
        self.device = device
        return snapshot

    def disconnect(self):
        if self.device is not None:
            device, self.device = self.device, None
            device.serial.close()

    def refresh(self):
        return self.device.read_feedback(), self.device.read_setpoints()

    def initialize(self):
        return self.device.initialize()

    def move(self, setpoints):
        return self.device.move(**asdict(setpoints))

    def apply_force_speed(self, setpoints):
        self.device.apply_force_speed(setpoints)


class ParameterInput:
    """输入框允许键入整数，滑块以整数步进同步输入框。"""

    def __init__(self, parent, title, units, low, high, value):
        self.title, self.low, self.high = title, low, high
        self.value = tk.StringVar(value=str(value))
        self.slider = tk.DoubleVar(value=value)

        row = ttk.Frame(parent, style="Card.TFrame")
        row.pack(fill="x", pady=(0, 9))
        row.columnconfigure(0, weight=1)
        ttk.Label(row, text=title, style="Label.TLabel").grid(row=0, column=0, sticky="w")
        self.entry = ttk.Entry(row, width=7, textvariable=self.value, justify="right")
        self.entry.grid(row=0, column=1, padx=(8, 5))
        ttk.Label(row, text=units, width=2, style="Muted.TLabel").grid(row=0, column=2)
        ttk.Scale(
            row, from_=low, to=high, variable=self.slider, command=self._slide, style="Control.Horizontal.TScale"
        ).grid(row=1, column=0, columnspan=3, sticky="ew", pady=(6, 1))
        ttk.Label(row, text=f"{low} {units}", style="Muted.TLabel").grid(row=2, column=0, sticky="w")
        ttk.Label(row, text=f"{high} {units}", style="Muted.TLabel").grid(
            row=2, column=1, columnspan=2, sticky="e"
        )
        self.value.trace_add("write", self._typed)

    def _slide(self, value):
        self.value.set(str(round(float(value))))

    def _typed(self, *_):
        try:
            number = self.get()
        except ValueError:
            return
        if self.slider.get() != number:
            self.slider.set(number)

    def get(self):
        try:
            number = int(self.value.get())
        except ValueError:
            raise ValueError(f"{self.title}必须为 {self.low}～{self.high} 的整数") from None
        cli.check_range(self.title, number, self.low, self.high)
        return number

    def set(self, value):
        self.value.set(str(value))


class GripperApp:
    def __init__(self, root, settings_file=SETTINGS_FILE):
        self.root = root
        self.settings_file = settings_file
        self.root.title("PGEA-50-26 夹爪调试")
        self.root.geometry("1040x820")
        self.root.minsize(940, 800)
        self.root.configure(background=BACKGROUND)
        self.root.protocol("WM_DELETE_WINDOW", self.close)

        self.samples = SimpleQueue()
        self.session = Session(self.samples.put)
        self.worker = ThreadPoolExecutor(max_workers=1, thread_name_prefix="gripper")
        self.pending = None
        self.polling = False
        self.queued_action = None
        self.connected = False
        self.closing = False
        self.next_poll = 0.0
        self.feedback = None
        self.device_values = None

        load_error = None
        try:
            connection, setpoints = load_settings(settings_file)
        except (OSError, KeyError, TypeError, ValueError) as exc:
            connection, setpoints = Connection(), Setpoints()
            load_error = f"读取本地配置失败，已使用默认值。{exc}"

        self.fields = {name: tk.StringVar(value=str(value)) for name, value in asdict(connection).items()}
        self.link_text = tk.StringVar(value="未连接")
        self.updated = tk.StringVar(value="等待设备连接")
        self.notice = tk.StringVar(value="选择串口后点击连接")
        self.values = {name: tk.StringVar(value="—") for name in (
            "init", "grip", "alarm", "position", "target", "force", "speed", "speed_set", "current"
        )}

        self._styles()
        self._build(setpoints)
        self.scan_ports()
        self._update_buttons()
        if load_error:
            self._notice(load_error, error=True)
        self.root.after(50, self._tick)

    def _styles(self):
        style = ttk.Style(self.root)
        style.theme_use("clam")
        family = "Noto Sans CJK SC"
        # 较高的 Xft DPI 可能再次放大像素字体，按实际测量校正以免控件被裁切。
        measured = tkfont.Font(root=self.root, family=family, size=-100).measure("夹")
        dpi_scale = max(1, measured / 100)

        def font(pixels, *weight):
            return (family, -round(pixels / dpi_scale), *weight)

        self.root.option_add("*TCombobox*Listbox.font", f"{{{family}}} {font(15)[1]}")
        self.root.option_add("*TEntry.font", f"{{{family}}} {font(15)[1]}")
        self.root.option_add("*TCombobox.font", f"{{{family}}} {font(15)[1]}")
        style.configure(".", font=font(15), foreground=INK)
        style.configure("Page.TFrame", background=BACKGROUND)
        style.configure("Card.TFrame", background=WHITE, bordercolor=BORDER)
        style.configure("Card.TLabel", background=WHITE)
        style.configure("Label.TLabel", background=WHITE, font=font(15, "bold"))
        style.configure("Panel.TLabel", background=WHITE, font=font(19, "bold"))
        style.configure("Muted.TLabel", background=WHITE, foreground=MUTED)
        style.configure("Value.TLabel", background=WHITE, font=font(17, "bold"))
        style.configure("Title.TLabel", background=BACKGROUND, font=font(30, "bold"))
        style.configure("Subtitle.TLabel", background=BACKGROUND, foreground=MUTED)
        style.configure("Pill.TLabel", background="#e0e8f2", foreground=MUTED, padding=(13, 5))
        style.configure("Online.TLabel", background="#d9f3e8", foreground=GREEN, padding=(13, 5))
        style.configure("Fault.TLabel", background="#f9e5e6", foreground=RED, padding=(13, 5))
        style.configure("Notice.TLabel", background=BACKGROUND, foreground=INK)
        style.configure("Error.TLabel", background=BACKGROUND, foreground=RED)
        style.configure("TButton", padding=(10, 4), background="#f1f5fa", bordercolor=BORDER)
        style.map("TButton", background=[("active", "#e1eaf5")], foreground=[("disabled", "#78869a")])
        style.configure("Primary.TButton", background=ACCENT, foreground=WHITE, bordercolor=ACCENT)
        style.map(
            "Primary.TButton", background=[("disabled", "#e2e9f3"), ("active", "#154d9f")],
            foreground=[("disabled", "#78869a"), ("!disabled", WHITE)],
        )
        style.configure(
            "Control.Horizontal.TScale", background=ACCENT, troughcolor="#e3ebf6", bordercolor=BORDER,
            lightcolor=ACCENT, darkcolor=ACCENT,
        )
        style.configure("TEntry", padding=(6, 3), fieldbackground=WHITE, bordercolor=BORDER)
        style.configure("TCombobox", padding=(5, 3), bordercolor=BORDER)
        style.map("TCombobox", fieldbackground=[("readonly", WHITE)])

    def _build(self, setpoints):
        page = ttk.Frame(self.root, padding=(22, 15), style="Page.TFrame")
        page.pack(fill="both", expand=True)
        page.columnconfigure(0, weight=1)
        page.rowconfigure(2, weight=1)

        heading = ttk.Frame(page, style="Page.TFrame")
        heading.grid(row=0, column=0, sticky="ew", pady=(0, 12))
        heading.columnconfigure(0, weight=1)
        ttk.Label(heading, text="PGEA-50-26 夹爪调试", style="Title.TLabel").grid(row=0, column=0, sticky="w")
        ttk.Label(heading, text="RS-485 / Modbus RTU", style="Subtitle.TLabel").grid(row=1, column=0, sticky="w")
        self.link_label = ttk.Label(heading, textvariable=self.link_text, style="Pill.TLabel")
        self.link_label.grid(row=0, column=1, rowspan=2, sticky="e")

        self._build_connection(page)

        body = ttk.Frame(page, style="Page.TFrame")
        body.grid(row=2, column=0, sticky="nsew", pady=12)
        body.columnconfigure((0, 1), weight=1, uniform="panel")
        body.rowconfigure(0, weight=1)
        controls = ttk.Frame(body, style="Card.TFrame", padding=(17, 12), relief="solid", borderwidth=1)
        controls.grid(row=0, column=0, sticky="nsew", padx=(0, 6))
        feedback = ttk.Frame(body, style="Card.TFrame", padding=(17, 12), relief="solid", borderwidth=1)
        feedback.grid(row=0, column=1, sticky="nsew", padx=(6, 0))
        self._build_controls(controls, setpoints)
        self._build_feedback(feedback)

        footer = ttk.Frame(page, style="Page.TFrame")
        footer.grid(row=3, column=0, sticky="ew")
        self.notice_label = ttk.Label(footer, textvariable=self.notice, style="Notice.TLabel", wraplength=850)
        self.notice_label.pack(anchor="w")

    def _build_connection(self, parent):
        panel = ttk.Frame(parent, style="Card.TFrame", padding=(15, 8), relief="solid", borderwidth=1)
        panel.grid(row=1, column=0, sticky="ew")
        panel.columnconfigure(0, weight=1)
        fields = (
            ("port", "串口", None, 16),
            ("unit", "设备地址", None, 5),
            ("baudrate", "波特率", BAUD_RATES, 7),
            ("parity", "校验位", ("N", "E", "O"), 4),
            ("stopbits", "停止位", (1, 2), 4),
        )
        self.connection_widgets = []
        for column, (key, label, choices, width) in enumerate(fields):
            ttk.Label(panel, text=label, style="Muted.TLabel").grid(row=0, column=column, sticky="w", padx=(0, 10))
            if key == "unit":
                widget = ttk.Entry(panel, width=width, textvariable=self.fields[key])
            else:
                widget = ttk.Combobox(panel, values=choices or (), width=width, textvariable=self.fields[key])
            widget.grid(row=1, column=column, sticky="ew", padx=(0, 10))
            self.connection_widgets.append((widget, "readonly" if choices else "normal"))
        self.ports = self.connection_widgets[0][0]
        self.scan_button = ttk.Button(panel, text="扫描串口", command=self.scan_ports)
        self.scan_button.grid(row=1, column=5, padx=(0, 7))
        self.connect_button = ttk.Button(panel, text="连接设备", command=self.toggle_connection, style="Primary.TButton")
        self.connect_button.grid(row=1, column=6)

    def _build_controls(self, parent, setpoints):
        ttk.Label(parent, text="运动控制", style="Panel.TLabel").pack(anchor="w", pady=(0, 9))
        self.inputs = {
            "position": ParameterInput(parent, "目标位置", "‰", 0, 1000, setpoints.position),
            "force": ParameterInput(parent, "夹持力", "%", 20, 100, setpoints.force),
            "speed": ParameterInput(parent, "速度", "%", 1, 100, setpoints.speed),
        }
        actions = ttk.Frame(parent, style="Card.TFrame")
        actions.pack(fill="x")
        actions.columnconfigure((0, 1, 2), weight=1, uniform="actions")
        self.move_buttons = []
        for column, (label, target) in enumerate((("发送位置", None), ("全开", 1000), ("全闭", 0))):
            button = ttk.Button(
                actions, text=label, command=lambda position=target: self.move(position),
                style="Primary.TButton" if column == 0 else "TButton",
            )
            button.grid(row=0, column=column, sticky="ew", padx=(0, 5) if column < 2 else (0, 0))
            self.move_buttons.append(button)

        self.init_button = ttk.Button(actions, text="单向回零", command=self.initialize)
        self.init_button.grid(row=1, column=0, sticky="ew", padx=(0, 5), pady=(6, 0))
        self.apply_button = ttk.Button(actions, text="写入力和速度", command=self.apply_settings)
        self.apply_button.grid(row=1, column=1, sticky="ew", padx=(0, 5), pady=(6, 0))
        self.save_button = ttk.Button(actions, text="保存到本机", command=self.save)
        self.save_button.grid(row=1, column=2, sticky="ew", pady=(6, 0))

    def _build_feedback(self, parent):
        parent.columnconfigure(0, weight=1)
        ttk.Label(parent, text="设备反馈", style="Panel.TLabel").grid(row=0, column=0, sticky="w")
        self.refresh_button = ttk.Button(parent, text="刷新状态", command=self.refresh_now)
        self.refresh_button.grid(row=0, column=1, sticky="e")

        status = ttk.Frame(parent, style="Card.TFrame")
        status.grid(row=1, column=0, columnspan=2, sticky="ew", pady=(9, 6))
        status.columnconfigure(1, weight=1)
        for row, (name, label) in enumerate((("init", "初始化"), ("grip", "夹持状态"), ("alarm", "设备报警"))):
            ttk.Label(status, text=label, style="Muted.TLabel").grid(row=row, column=0, sticky="w", padx=(0, 16), pady=4)
            ttk.Label(status, textvariable=self.values[name], style="Label.TLabel").grid(row=row, column=1, sticky="w")

        table = ttk.Frame(parent, style="Card.TFrame")
        table.grid(row=2, column=0, columnspan=2, sticky="ew", pady=(4, 4))
        table.columnconfigure((1, 2), weight=1, uniform="readings")
        ttk.Separator(table).grid(row=0, column=0, columnspan=3, sticky="ew")
        for column, label in enumerate(("项目", "实时反馈", "设备设定回读")):
            ttk.Label(table, text=label, style="Muted.TLabel").grid(row=1, column=column, sticky="w", pady=7)
        measurements = (
            ("位置", "position", "target"),
            ("夹持力", None, "force"),
            ("速度", "speed", "speed_set"),
            ("电机电流", "current", None),
        )
        for row, (label, actual, setting) in enumerate(measurements, 2):
            ttk.Label(table, text=label, style="Label.TLabel").grid(row=row, column=0, sticky="w", padx=(0, 12), pady=6)
            for column, key in enumerate((actual, setting), 1):
                if key:
                    cell = ttk.Label(table, textvariable=self.values[key], style="Value.TLabel")
                else:
                    cell = ttk.Label(table, text="—", style="Muted.TLabel")
                cell.grid(row=row, column=column, sticky="w")

        ttk.Label(
            parent, text="速度和电流显示寄存器值，夹持力显示设定值。",
            style="Muted.TLabel", wraplength=370,
        ).grid(row=3, column=0, columnspan=2, sticky="w", pady=(3, 10))
        self.copy_button = ttk.Button(parent, text="将设备设定填入控制区", command=self.copy_settings)
        self.copy_button.grid(row=4, column=0, columnspan=2, sticky="w")
        ttk.Label(parent, textvariable=self.updated, style="Muted.TLabel", wraplength=360).grid(
            row=5, column=0, columnspan=2, sticky="w", pady=(7, 0)
        )

    def scan_ports(self):
        ports = list(list_ports.comports())
        # USB 串口优先，系统板载串口仍可在下拉列表选择。
        ports.sort(key=lambda item: (item.vid is None, item.device))
        self.ports.configure(values=[item.device for item in ports])
        if ports and not self.fields["port"].get():
            self.fields["port"].set(ports[0].device)

    def _connection(self, require_port=False):
        try:
            connection = Connection(
                self.fields["port"].get().strip(), int(self.fields["unit"].get()),
                int(self.fields["baudrate"].get()), self.fields["parity"].get(),
                int(self.fields["stopbits"].get()),
            )
        except ValueError:
            raise ValueError("设备地址、波特率和停止位必须为整数") from None
        return connection.validate(require_port)

    def _setpoints(self, position=None):
        if position is None:
            position = self.inputs["position"].get()
        return Setpoints(position, self.inputs["force"].get(), self.inputs["speed"].get()).validate()

    def _notice(self, text, error=False):
        self.notice.set(text)
        self.notice_label.configure(style="Error.TLabel" if error else "Notice.TLabel")

    def _link(self, text, style="Pill.TLabel"):
        self.link_text.set(text)
        self.link_label.configure(style=style)

    def _show_feedback(self, feedback):
        self.feedback = feedback
        status = feedback.status
        self.values["init"].set(cli.INIT_STATES.get(status.initialization, f"未知 0x{status.initialization:04X}"))
        self.values["grip"].set(cli.GRIP_STATES.get(status.grip, f"未知 0x{status.grip:04X}"))
        self.values["alarm"].set(
            f"0x{status.alarm:04X} {cli.ALARM_NAMES.get(status.alarm, '未知报警')}" if status.alarm else "无"
        )
        self.values["position"].set(f"{status.position} ‰" if 0 <= status.position <= 1000 else "—")
        self.values["speed"].set(str(feedback.speed))
        self.values["current"].set(str(feedback.current))
        self.updated.set(f"最近更新  {time.strftime('%H:%M:%S')}")

    def _show_snapshot(self, snapshot):
        feedback, settings = snapshot
        self._show_feedback(feedback)
        self.device_values = settings
        self.values["target"].set(f"{settings.position} ‰")
        self.values["force"].set(f"{settings.force} %")
        self.values["speed_set"].set(f"{settings.speed} %")

    def _clear_feedback(self, message):
        self.feedback = self.device_values = None
        for value in self.values.values():
            value.set("—")
        self.updated.set(message)

    def _update_buttons(self):
        busy = self.queued_action is not None or (self.pending is not None and not self.polling)
        locked = busy or self.closing
        for widget, normal in self.connection_widgets:
            widget.configure(state="disabled" if self.connected or locked else normal)
        self.scan_button.configure(state="disabled" if self.connected or locked else "normal")
        self.connect_button.configure(state="disabled" if locked else "normal")
        self.connect_button.configure(text="断开连接" if self.connected else "连接设备")
        self.refresh_button.configure(state="normal" if self.connected and not locked else "disabled")

        status = self.feedback.status if self.feedback is not None else None
        healthy = bool(self.connected and status and not locked and not status.alarm and
                       status.initialization != cli.CALIBRATION_ERROR)
        idle = healthy and status.grip != cli.MOVING
        self.apply_button.configure(state="normal" if idle and status.initialization != cli.INITIALIZING else "disabled")
        can_init = idle and status.initialization in (cli.UNINITIALIZED, cli.INITIALIZING, cli.READY)
        self.init_button.configure(state="normal" if can_init else "disabled")
        for button in self.move_buttons:
            button.configure(state="normal" if idle and status.initialization == cli.READY else "disabled")
        self.copy_button.configure(state="normal" if self.device_values and not locked else "disabled")
        self.save_button.configure(state="disabled" if self.closing else "normal")

    def _start(self, operation, callback, *, polling=False):
        if self.pending is not None:
            # 用户点击后，让当前查询先收完，再发操作指令。
            self.queued_action = operation, callback
        else:
            self.polling = polling
            self.pending = self.worker.submit(operation), callback
        self._update_buttons()

    def _tick(self):
        # Tk 控件只在主线程更新。动作轮询有多帧时，界面只绘制最近一帧。
        latest = None
        try:
            while True:
                latest = self.samples.get_nowait()
        except Empty:
            if latest is not None and self.connected and not self.closing:
                self._show_feedback(latest)

        if self.pending is not None and self.pending[0].done():
            future, callback = self.pending
            self.pending = None
            self.polling = False
            if not self.closing:
                callback(future)
                if self.queued_action is not None:
                    operation, callback = self.queued_action
                    self.queued_action = None
                    self._start(operation, callback)
                self._update_buttons()

        if self.closing:
            if self.pending is None:
                # 等待在途请求退出后，再由串口所属线程关闭连接。
                self.worker.submit(self.session.disconnect)
                self.worker.shutdown(wait=True)
                self.root.destroy()
                return
        elif self.connected and self.pending is None and time.monotonic() >= self.next_poll:
            self._start(self.session.refresh, self._refreshed, polling=True)
        self.root.after(50, self._tick)

    def toggle_connection(self):
        if self.connected:
            self._notice("正在断开串口")
            self._start(self.session.disconnect, self._disconnected)
            return
        try:
            connection = self._connection(require_port=True)
        except ValueError as exc:
            self._notice(str(exc), error=True)
            return
        self._link("正在连接")
        self._notice(f"正在读取 {connection.port} 的设备状态")
        self._start(lambda: self.session.connect(connection), self._connected)

    def _connected(self, future):
        try:
            snapshot = future.result()
        except (cli.GripperError, SerialException, ValueError, OSError) as exc:
            self._link("连接失败", "Fault.TLabel")
            self._notice(str(exc), error=True)
            return
        self.connected = True
        self._link("设备已连接", "Online.TLabel")
        self._show_snapshot(snapshot)
        self.next_poll = time.monotonic() + POLL_SECONDS
        self._notice("已连接，正在自动刷新设备反馈")

    def _disconnected(self, future):
        self.connected = False
        self._link("未连接")
        self._clear_feedback("等待设备连接")
        try:
            future.result()
        except OSError as exc:
            self._notice(f"串口关闭时遇到错误。{exc}", error=True)
        else:
            self._notice("已断开串口")

    def refresh_now(self):
        if self.connected and (self.pending is None or self.polling):
            self._start(self.session.refresh, self._refreshed)

    def _refreshed(self, future):
        try:
            snapshot = future.result()
        except (cli.GripperError, OSError) as exc:
            self._link("反馈中断", "Fault.TLabel")
            self._clear_feedback(f"读取失败，正在重试。{exc}")
            self.next_poll = time.monotonic() + 1.0
        else:
            self._link("设备已连接", "Online.TLabel")
            self._show_snapshot(snapshot)
            self.next_poll = time.monotonic() + POLL_SECONDS

    def initialize(self):
        self._notice("正在等待单向回零完成")
        self._start(self.session.initialize, self._action_finished)

    def move(self, position=None):
        try:
            setpoints = self._setpoints(position)
        except ValueError as exc:
            self._notice(str(exc), error=True)
            return
        if position is not None:
            self.inputs["position"].set(position)
        self._notice(f"正在移动到 {setpoints.position} ‰")
        self._start(
            lambda: self.session.move(setpoints),
            lambda future: self._action_finished(future, require_open=position == 1000),
        )

    def apply_settings(self):
        try:
            setpoints = self._setpoints(position=0)
        except ValueError as exc:
            self._notice(str(exc), error=True)
            return
        self._notice("正在写入夹持力与速度")
        self._start(lambda: self.session.apply_force_speed(setpoints), self._action_finished)

    def _action_finished(self, future, require_open=False):
        try:
            status = future.result()
            if require_open and status.grip != cli.AT_POSITION:
                raise cli.GripperError(f"张开未到位。{status}")
        except (cli.GripperError, OSError) as exc:
            self._notice(str(exc), error=True)
        else:
            self._notice(str(status) if status is not None else "夹持力和速度已写入，设备回读一致")
        # 写操作有可能只完成一部分，立即用设备回读刷新显示。
        self.next_poll = 0.0

    def copy_settings(self):
        try:
            settings = self.device_values.validate()
        except ValueError as exc:
            self._notice(f"设备设定超出控制范围。{exc}", error=True)
            return
        for name, value in asdict(settings).items():
            self.inputs[name].set(value)
        self._notice("已将设备设定填入控制区")

    def save(self):
        try:
            save_settings(self.settings_file, self._connection(), self._setpoints())
        except (OSError, ValueError) as exc:
            self._notice(f"本地保存失败。{exc}", error=True)
        else:
            self._notice(f"已保存到本机 {self.settings_file.name}")

    def close(self):
        self.closing = True
        self._notice("正在关闭串口连接")
        self._update_buttons()


def main():
    root = tk.Tk()
    GripperApp(root)
    root.mainloop()


if __name__ == "__main__":
    main()
