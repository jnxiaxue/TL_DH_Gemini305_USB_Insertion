# PICO 遥操作 TCB605F 虚拟机械臂

PICO 头显上的 XRoboToolkit 将手柄数据发给电脑。电脑上的 PXREA SDK 负责收数据，ROS 2 Humble 和 MoveIt 2 负责计算并执行虚拟臂的运动。画面在电脑的 RViz 显示。

本目录只启动 `mock_components/GenericSystem`，不启动天链实机驱动。ROS 默认使用域 176，且只允许本机通信。厂家的 ROS 2 源码和配置没有改动。

## 第一次使用 PICO 4 Ultra

1. 在有光线、无障碍物的室内给头显充电，取下前置摄像头的出厂保护膜，装好手柄腕带。抽出手柄电池绝缘片，或按电池仓极性装好 AA 电池。之后短按手柄的 Home 键即可唤醒。
2. 长按头显电源键约 3 秒，状态灯亮白后戴上。调节后侧旋钮和顶部头带，按画面完成语言、Wi-Fi、账户和安全边界设置。头显和电脑需要连到同一个可互访的局域网。
3. 用手柄指向菜单，食指按前方扳机确认。需要把画面移回正前方时，看向正前方，长按手柄 Home 键约 1 秒。虚拟臂跟随用右手柄侧面的握把，由中指按住。
4. 如果系统菜单没有出现手柄，先按手柄 Home 键唤醒。仍未连接时，在头显的「设置 → 手柄」选择配对，同时按住对应手柄的 Home 键和前方扳机，直到指示灯红蓝交替闪烁，然后按头显提示完成。

参见 [PICO 4 Ultra 官方用户指南](https://p3-pico-website-sucai-cn.picovr.com/tos-cn-i-7nie2q2al3/pico4-ultra-user-guide-cn.pdf)。

## 用真实 PICO 手柄控制虚拟臂

头显已经安装 XRoboToolkit、电脑已经准备好 PC Service 时，在项目根目录分别运行以下命令。已运行的服务或仿真窗口可以沿用。

```bash
# 终端 1
./pico_sim/run.sh service

# 终端 2
./pico_sim/run.sh sim

# 终端 3
./pico_sim/run.sh pico
```

在头显的 XRoboToolkit 中连上电脑，开启 `Controller` 和 `Send`。右手先松开侧面的握把，再用中指按住握把，小幅移动手柄。电脑的 RViz 会显示虚拟臂，可以松开握把停止跟随。

### USB 有线遥操

USB 模式通过 ADB 把头显上的 TCP 63901 转发到电脑的 PC Service。继续使用原有的 `service`、`sim` 和 `pico`，手柄映射和 B 键回位也保持不变。头显无需开启 USB 网络共享。

1. 用支持数据传输的 USB 线连接头显和电脑。头显需启用 USB 调试，并确认「允许 USB 调试」。在电脑执行 `./pico_sim/run.sh adb devices -l`，确认头显状态为 `device`。
2. 保持 `./pico_sim/run.sh service` 在运行。在项目根目录执行 `./pico_sim/run.sh usb-on`，建立 USB 转发。
3. 在头显的 XRoboToolkit 里打开手动输入 IP 的窗口，连接 `127.0.0.1`，开启 `Controller` 和 `Send`。核对界面上的 `PC Service` 地址为 `127.0.0.1`。该地址会走 USB 转发，即使头显的 Wi-Fi 仍然打开。
4. 如需检查是否收到手柄帧，先运行 `./pico_sim/run.sh probe --seconds 5`。看到 `frames=...` 后，等探针退出再启动遥操。
5. 在两个终端分别运行 `./pico_sim/run.sh sim` 和 `./pico_sim/run.sh pico`。已经启动的仿真窗口可以沿用。松开握把再握紧，即可移动虚拟臂。

用 `./pico_sim/run.sh usb-status` 查看转发是否存在。重新插线或重启后，可再执行一次 `usb-on`，然后让头显重新连接 `127.0.0.1`。切回无线时，头显和电脑连到同一局域网，在头显里选择电脑的局域网 IP，再确认 `Controller` 和 `Send`。如需清理 USB 转发，在头显仍插着线时运行 `./pico_sim/run.sh usb-off`。切换连接时可以保留 PC Service 和仿真窗口。

### 调整 PICO 手柄到机械臂的映射

修改 [pico_sim/teleop.py](teleop.py)。每次握紧侧面握把，程序会记录当时的手柄和机械臂末端位姿，之后根据手柄相对该起点的变化计算末端目标。

| 要调整的效果 | 代码位置 | 当前设置 |
| --- | --- | --- |
| 手柄各轴对应机械臂的哪个方向 | [第 32 行 `FRAME_MAP`](teleop.py#L32) | 以机械臂基座 `link0` 为参考，基座 X 对应手柄 −Z，基座 Y 对应手柄 −X，基座 Z 对应手柄 +Y |
| 手移动一点，机械臂跟多少 | [第 220–222 行 `delta_xyz`](teleop.py#L220-L222) | 平移倍率为 `0.35`，手移动 10 cm 时，末端目标移动 3.5 cm。`0.15` 是末端目标相对于本次握紧起点的最大位移，单位为米 |
| 手腕转一点，末端跟转多少 | [第 224–229 行 `axis_delta`](teleop.py#L224-L229) | 旋转倍率为 `0.60`。`0.5` 是末端目标相对于本次握紧起点的最大转角，单位为弧度，约 29° |

`FRAME_MAP` 同时用于平移和旋转。如果只有平移的一个方向反了，可以在第 220 行单独给对应的基座轴取反。例如，下面这行只反转基座 X 方向的平移，保持 Y、Z 和手腕旋转的设置。

```python
delta_xyz = FRAME_MAP.apply(delta) * np.array([-0.35, 0.35, 0.35])
```

调试 USB 对准时，可以先把平移倍率从 `0.35` 降到 `0.15`，然后用以下命令试平移。此模式保持握紧时的末端姿态。握紧后分别小幅移动前后、左右和上下，观察 RViz 中末端的移动方向。

```bash
./pico_sim/run.sh pico --position-only
```

每次保存代码后，只需在遥操终端按 Ctrl+C，然后重新运行 `pico`。RViz 和 PC Service 可以继续运行。平移调好后，使用不带 `--position-only` 的命令恢复旋转跟随。

### 重新启动后虚拟臂不动

平时结束仿真时，可以先在遥操终端按 Ctrl+C，再在仿真终端按 Ctrl+C。只重开仿真时，PC Service 可以保持运行。重新启动 `sim` 和 `pico` 后，等遥操终端显示 `Right-controller data received`，然后松开右手柄握把再握紧。

如果一直显示 `Waiting: no fresh right-controller pose`，先停掉 `pico`，运行下面的探针。从头显确认 XRoboToolkit 在前台、已连接电脑，并且 `Controller` 和 `Send` 已开启。

```bash
./pico_sim/run.sh probe --seconds 5
```

如果仍显示 `No SDK frames received`，在原 PC Service 终端按 Ctrl+C，然后重新运行 `./pico_sim/run.sh service`。在头显中重新连接电脑，再开启 `Controller` 和 `Send`。探针开始持续显示 `frames=...` 后，等探针退出再启动 `pico`。如果仿真已经打开，可以继续用原来的 RViz 窗口。

### 用右手柄 B 键回零位

按一下右手柄的 B 键，虚拟臂会回到设定的零位，无需按住侧面握把。回位期间暂停手柄跟随，回位结束后松开握把再握紧即可恢复。长按 B 只触发一次。

编辑 [home_positions.yaml](home_positions.yaml) 中 `home_positions_deg` 下的 `joint1` 到 `joint6`。默认六轴都是 0°，每行右侧注明了该关节的仿真位置限位。保存后，下次按 B 即可读取新设定，超限时会拒绝回位。仿真启动时的姿态由 [initial_positions.yaml](initial_positions.yaml) 单独设置。

回位通过仿真关节控制器插值执行，未做碰撞规划。本功能仅用于虚拟臂。

### 用右手柄 A 键开合 PGE-50-26

启动 `sim` 后，RViz 会显示装在 TCB605F 末端的夹爪本体、两件法兰和两个定制指尖。启动时夹爪与 STEP 装配体一样处于完全张开状态。运行 `pico` 后，按右手柄 **A** 夹紧，松开再按 **A** 张开，长按只切换一次。A 键无需握住侧面握把，B 键只控制机械臂回零。有线和无线都可以使用。

先在头显 XRoboToolkit 中**关闭 `Switch w/ A Button`**，并保留 `Controller` 和 `Send` 开启，否则 A 键可能暂停发送。调试时可以用 `./pico_sim/run.sh probe --seconds 5` 查看按下时是否显示 `A=1`。

- [开合参数和安装位姿](gripper/positions.yaml) 中的 `open_m`、`closed_m` 是每侧手指相对于完全张开姿态的向内位移，单位为米。`move_time_s` 控制开合时间。修改后重启 `sim` 和 `pico`。
- 现有 CAD 在完全张开时的最小指尖间隙约为 17.8 mm。默认每侧内移 8.75 mm，闭合后的最小间隙约为 0.3 mm。日后对准 USB 插头时，可按实际夹持面的尺寸调小 `closed_m`。
- `mount_xyz` 和 `mount_rpy` 调整相对腕部 `link6` 的安装位姿。当前把圆形法兰端面中心对到 `link6` 原点，夹爪朝其 +Z 方向伸出。机械臂遥操仍以 `link6` 为目标控制点。
- [模型定义](gripper/tcb605f_with_gripper.urdf.xacro) 和 [A 键控制](sim_gripper.py) 都在 `pico_sim`。网格从 [原始 STEP 装配体](../PGE-50-26/models/DH-pge-50-26.STEP) 导出，运行仿真时无需安装 CAD 转换工具。

现有仿真可检查安装、开合和几何对准。它不模拟夹持力、摩擦或夹住后带动 USB 插头。

## 不接头显的自动演示

`mock` 生成模拟手柄输入，虚拟臂会自行演示，移动真实手柄不会影响它。

```bash
# 终端 1
./pico_sim/run.sh sim

# 终端 2
./pico_sim/run.sh mock
```

虚拟臂会重复演示跟随、松手停止、再次握持跟随，以及掉线后保持。按 Ctrl+C 结束模拟输入，再启动真实手柄输入。两个输入程序应分开运行。

若在另一台 Ubuntu 22.04 电脑上遇到 `libgeometric_shapes` 版本不匹配，可运行 `./pico_sim/run.sh prepare`。脚本只将软件包解包到用户缓存。本机已完成这一步。无桌面时可运行 `./pico_sim/run.sh sim use_rviz:=false`。

## 接入 PICO 4 Ultra

1. 首次安装使用 [XRoboToolkit-PICO v1.1.1 APK](https://github.com/XR-Robotics/XRoboToolkit-Unity-Client/releases/download/v1.1.1/XRoboToolkit-PICO-1.1.1.apk)。本机已有与官方发布 SHA-256 一致的 APK，文件在 `~/.cache/tcb605f_pico_sim/XRoboToolkit-PICO-1.1.1.apk`。当前 A9210 头显上已装同一份 APK，可跳过安装。
2. 让头显和电脑连到同一个可互访的局域网，在电脑终端运行 `./pico_sim/run.sh service`。本机已将 [官方 PC Service v1.0.0](https://github.com/XR-Robotics/XRoboToolkit-PC-Service/releases/tag/v1.0.0) 解包到用户缓存。在另一台 Ubuntu 22.04 x86_64 电脑上可用 `./pico_sim/run.sh prepare-xr` 准备，不需要 sudo。
3. 打开头显里的 XRoboToolkit，选择电脑的局域网 IP。看到 `WORKING` 后，勾选手柄数据 `Controller`，将 `Send` 打开。
4. 在电脑上运行 `./pico_sim/run.sh probe`。移动右手柄并按、松侧面的握把，确认 `xyz`、`xyzw` 和 `grip` 随动作变化。正常情况下松手时 `grip` 接近 0，握紧时接近 1。按住右手柄 B 键约一秒，确认探针显示 `B=1`，松开后显示 `B=0`。
5. 保持虚拟臂和 PC Service 运行，另开终端运行 `./pico_sim/run.sh pico`。先松开右手柄的握把，再握紧并小幅移动。想单独验证平移方向时，可以运行 `./pico_sim/run.sh pico --position-only`。

如果探针输出 `SDK frames received` 但提示缺少 `Controller`，说明头显的数据已到电脑。回到头显 XRoboToolkit 主界面，勾选 Tracking 区的 `Controller`，并确认 Data & Control 区的 `Send` 已勾选。用 A 键控制夹爪时，请关闭 `Switch w/ A Button`。

侧面握把控制是否跟随，每次重新握紧会以当前位置为基准。手柄数据超过 250 毫秒未更新会停止追随，恢复后要松手再握。本轮实现用于虚拟臂。实物手柄追踪丢失时 SDK 如何更新数据、实际动作方向和手感，需要用头显配对后验证。

### 用 USB 安装 APK

在头显打开「设置 → 通用 → 关于」，连续点击「软件版本」直到出现开发者选项。在「开发者」里启用 USB 调试。系统版本不同，菜单名字可能略有差别。

用能传数据的 USB 线把开机的头显接到电脑，戴上头显并确认「允许 USB 调试」弹窗。电脑上的 ADB 已放在用户缓存中，可以通过项目脚本使用。

```bash
./pico_sim/run.sh adb devices -l
./pico_sim/run.sh install-headset
```

第一条显示设备状态是 `device` 后，再执行第二条。若显示 `unauthorized`，回头显确认授权。若设备列表为空，先确认头显已唤醒、USB 调试已打开，且使用的是支持数据传输的线。第二条返回 `Success` 后，到头显应用库打开 XRoboToolkit。安装完成后可以拔掉 USB 线，通过 Wi-Fi 发送手柄数据。

如果安装报 `INSTALL_FAILED_UPDATE_INCOMPATIBLE`，先检查头显现有版本。这个错误表示头显已装了同包名但签名不同的应用。先打开头显原有的 XRoboToolkit，尝试连接 PC Service 并通过 `./pico_sim/run.sh probe` 验证手柄数据。卸载会移除现有应用和本地设置，应在确认需要换版本之后再处理。

## Python 示例仓库的用途

[XRoboToolkit-Teleop-Sample-Python](https://github.com/XR-Robotics/XRoboToolkit-Teleop-Sample-Python) 是独立的电脑端示例，包含 MuJoCo 的 UR5e 遥操和其他机器人示例。它使用同一套 XRoboToolkit 输入，可参考手柄映射、位姿处理和数据采集。本项目首轮联调直接使用当前目录的 TCB605F 虚拟控制，无需安装示例仓库的 Conda 环境或运行其中的实机脚本。
