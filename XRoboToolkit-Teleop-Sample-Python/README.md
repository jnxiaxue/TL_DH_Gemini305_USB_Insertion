# XRoboToolkit-Teleop-Sample-Python

Pico teleoperation demo written in python for both mujoco simulation and robot hardware.

## Overview

This project provides a framework for controlling robots in robot hardware and MuJoCo simulation through XR (VR/AR) input devices. It allows users to manipulate robot arms using natural hand movements captured through XR controllers.

## Installation
1. Download and install [XRoboToolkit PC Service](https://github.com/XR-Robotics/XRoboToolkit-PC-Service). Run the installed program before running the following demo.

2.  **Clone the repository:**
    ```bash
    git clone https://github.com/XR-Robotics/XRoboToolkit-Teleop-Sample-Python.git
    cd XRoboToolkit-Teleop-Sample-Python
    ```

3.  **Installation**
    **Note:** The setup scripts are currently only tested on Ubuntu 22.04.
    It is recommended to setup a Conda environment and install the project using the included script.
    ```bash
    bash setup_conda.sh --conda <optional_env_name>
    conda activate <env_name>
    bash setup_conda.sh --install
    ```

    If installing on system python:
    ```bash
    bash setup.sh
    ```

## Usage
Use the following instructions to run example scripts. For a more detailed description, please refer to [`teleop_details.md`](teleop_details.md).

### Running the MuJoCo Simulation Demo

To run the teleoperation demo with a UR5e robot in MuJoCo simulation:

```bash
python scripts/simulation/teleop_dual_ur5e_mujoco.py
```
This script initializes the [`MujocoTeleopController`](xrobotoolkit_teleop/simulation/mujoco_teleop_controller.py) with the UR5e model and starts the teleoperation loop.

### Running the Placo Visualization Demo

To run the teleoperation demo with a UR5e robot in Placo visualization:

```bash
python scripts/simulation/teleop_x7s_placo.py
```
This script initializes the [`PlacoTeleopController`](xrobotoolkit_teleop/simulation/placo_teleop_controller.py) with the X7S robot and starts the teleoperation loop.

### Running Dexterous Hand Teleop Simulation
- Shadow hand simulation in Mujoco
    ```bash
    python scripts/simulation/teleop_shadow_hand_mujoco.py
    ```

- Inspire hand in Placo Visualization
    ```bash
    scripts/simulation/teleop_inspire_hand_placo.py
    ```

### Running the Hardware Demo (Dual UR5 Arms and Dynamixel-based Head)

To run the teleoperation demo with the physical dual UR arms and Dynamixel-based head:

1.  **Normal Operation:**
    ```bash
    python scripts/hardware/teleop_dual_ur5e_hardware.py
    ```
    This script initializes the [`DynamixelHeadController`](xrobotoolkit_teleop/hardware/dynamixel.py) and [`DualArmURController`](xrobotoolkit_teleop/hardware/ur.py) and starts the teleoperation loops for both head tracking and arm control.

2.  **Resetting Arm Positions:**
    If you need to reset the UR arms to their initial/home positions and initialize the robotiq grippers, you can run the script with the `--reset` flag:
    ```bash
    python scripts/hardware/teleop_dual_ur5e_hardware.py --reset
    ```
    This will execute the reset procedure defined in the [`DualArmURController`](xrobotoolkit_teleop/hardware/ur.py) and then exit.

3.  **Visualizing IK results:**
    To visualize the inverse kinematics solution with placo during teleoperation, run the script with the `--visualize_placo` flag.
    ```bash
    python scripts/hardware/teleop_dual_ur5e_hardware.py --visualize_placo
    ```

### Running ARX R5 Hardware Demo

To run the teleoperation demo with dual ARX R5 robotic arms:

```bash
python scripts/hardware/teleop_dual_arx_r5_hardware.py
```

This script initializes the [`ARXR5TeleopController`](xrobotoolkit_teleop/hardware/arx_r5_teleop_controller.py) for dual arm control with built-in grippers.

### Running Galaxea R1 Lite Humanoid Demo

To run the teleoperation demo with the Galaxea R1 Lite humanoid robot:

```bash
python scripts/hardware/teleop_r1lite_hardware.py
```

This script initializes the [`GalaxeaR1LiteTeleopController`](xrobotoolkit_teleop/hardware/galaxea_r1_lite_teleop_controller.py) for mobile manipulator control, the controller communicates with the robot hardware via ROS.

## Data Collection

### Collecting Teleoperation Data

The framework automatically logs teleoperation sessions when running hardware demos. Data collection includes:

- **Robot joint states** and end effector poses
- **Camera streams** from multiple viewpoints
- **User input data** from XR controllers
- **Timestamp synchronization** across all data streams

#### Starting Data Collection

1. **Run any hardware teleoperation script:**
   ```bash
   python scripts/hardware/teleop_dual_arx_r5_hardware.py
   ```

2. **Press B button** on the VR controller to start/stop logging
   - First press: Start data logging
   - Second press: Stop logging and save data to disk

3. **Emergency stop:** Press right joystick click to discard current session

#### Data Storage

Collected data is saved as `.pkl` files in the `logs/` directory with timestamps:
```
logs/
├── <robot_name>/
│   └── teleop_log_YYYYMMDD_HHMMSS_<session_id>.pkl
└── <another_robot>/
    ├── teleop_log_YYYYMMDD_HHMMSS_<session_id>.pkl
    └── teleop_log_YYYYMMDD_HHMMSS_<session_id>.pkl
```

### Validating Collected Data

Use the provided analysis script to verify data integrity and examine collected datasets:

```bash
python scripts/misc/test_data_log_analysis.py logs/<robot_name>/teleop_log_YYYYMMDD_HHMMSS_1.pkl
```

This script will:
- Display available data fields and their types
- Verify robot states and camera images are properly saved
- Show sample entries and data statistics
- Count total logged entries

### Converting to LeRobot Dataset

For training imitation learning models, convert collected data to [LeRobot](https://github.com/huggingface/lerobot) format using this example conversion script:

**Example:** [ARX Dual Arm Data Converter](https://github.com/zhigenzhao/openpi/blob/dev/finetuning/examples/arx_r5/arx_dual/convert_dual_arm_data_to_lerobot.py)

This conversion enables:
- Standardized dataset format for machine learning
- Integration with LeRobot training pipelines  
- Support for various imitation learning algorithms
- Easy data sharing and reproducibility

## Teleoperation Guide

### Tracking Modes

The teleoperation system supports multiple tracking modes for controlling robot end effectors:

#### 1. Controller Tracking (Default)
- **Description**: Uses VR/AR controller poses to control robot end effectors
- **Use Case**: Primary method for precise manipulation tasks
- **Configuration**: Set `pose_source` to `"left_controller"` or `"right_controller"`
- **Tracking**: Full 6DOF pose (position + orientation) or 3DOF position-only

#### 2. Hand Tracking
- **Description**: Uses hand pose estimation from XR cameras
- **Use Case**: Natural hand gesture control

#### 3. Head Tracking
- **Description**: Uses headset pose for controlling specific robot components
- **Use Case**: Head/neck control for humanoid robots or camera orientation

#### 4. Motion Tracker Tracking
- **Description**: Uses additional motion tracking devices for controlling auxiliary robot links
- **Use Case**: Multi-point control (e.g., elbow position while controlling end effector)
- **Configuration**: Add `motion_tracker` config with device serial and target link
- **Note**: Not recommended for 6DOF arms like UR5e; better suited for redundant arms

### Controller Button Functions

When using VR controllers for teleoperation, the following button mappings apply:

#### **Grip Buttons**
- **Left Grip** (`left_grip`): Activates left arm teleoperation
- **Right Grip** (`right_grip`): Activates right arm teleoperation
- **Function**: Hold to enable arm control, release to deactivate

#### **Trigger Buttons**
- **Left Trigger** (`left_trigger`): Controls left gripper/hand
- **Right Trigger** (`right_trigger`): Controls right gripper/hand
- **Function**: Analog control (0.0 = fully open, 1.0 = fully closed)

#### **System Buttons**
- **A Button**: Reserved for system functions
- **B Button**: Toggle data logging on/off
  - Press once: Start logging
  - Press again: Stop logging and save data

#### **Joysticks/Touchpads**
- **Left Joystick**: Linear velocity commands for mobile robots
- **Right Joystick**: Angular velocity commands for mobile robots
- **Right Axis Click**: stop data logging (discards current data)


## Dependencies
XR Robotics dependencies:
- [`xrobotookit_sdk`](https://github.com/XR-Robotics/XRoboToolkit-PC-Service-Pybind): Python binding for XRoboToolkit PC Service SDK, MIT License

Robotics Simulation and Solver
- [`mujoco`](https://github.com/google-deepmind/mujoco): robotics simulation, Apache 2.0 License
- [`placo`](https://github.com/rhoban/placo): inverse kinematics, MIT License

Hardware Control
- [`dynamixel_sdk`](https://github.com/ROBOTIS-GIT/DynamixelSDK.git): Dynamixel control functions, Apache-2.0 License
- [`ur_rtde`](https://gitlab.com/sdurobotics/ur_rtde): interface for controlling and receiving data from a UR robot, MIT License
- [`ARX R5 SDK`](https://github.com/zhigenzhao/R5/tree/dev/python_pkg): Interface for controlling ARX R5 robotic arms

## License
This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

# 中文版

XRoboToolkit-Teleop-Sample-Python 是一套用 Python 编写的 PICO 遥操作示例，适用于 MuJoCo 仿真和机器人实机。

## 项目概述

本项目提供一个通过 XR（VR 或 AR）输入设备控制机器人的框架。用户移动 XR 手柄，系统采集手柄位姿并将动作映射到机械臂末端，可在仿真或实机上运行。

## 安装

1. 下载并安装 [XRoboToolkit PC Service](https://github.com/XR-Robotics/XRoboToolkit-PC-Service)，在运行示例前先启动该服务。

2. 克隆仓库并进入项目目录。

   ```bash
   git clone https://github.com/XR-Robotics/XRoboToolkit-Teleop-Sample-Python.git
   cd XRoboToolkit-Teleop-Sample-Python
   ```

3. 安装项目。安装脚本目前只在 Ubuntu 22.04 上测试过。建议创建 Conda 环境，再使用仓库提供的脚本安装。

   ```bash
   bash setup_conda.sh --conda <optional_env_name>
   conda activate <env_name>
   bash setup_conda.sh --install
   ```

   如果使用系统 Python，执行以下命令。

   ```bash
   bash setup.sh
   ```

## 运行示例

更多配置说明见 [`teleop_details.md`](teleop_details.md)。

### MuJoCo 仿真

运行双 UR5e 机械臂遥操作示例。

```bash
python scripts/simulation/teleop_dual_ur5e_mujoco.py
```

脚本使用 UR5e 模型初始化 [`MujocoTeleopController`](xrobotoolkit_teleop/simulation/mujoco_teleop_controller.py)，然后启动遥操作循环。

### Placo 可视化

运行 X7S 机器人遥操作示例。

```bash
python scripts/simulation/teleop_x7s_placo.py
```

脚本使用 X7S 模型初始化 [`PlacoTeleopController`](xrobotoolkit_teleop/simulation/placo_teleop_controller.py)，然后启动遥操作循环。

### 灵巧手仿真

- 在 MuJoCo 中遥操作 Shadow Hand。

  ```bash
  python scripts/simulation/teleop_shadow_hand_mujoco.py
  ```

- 在 Placo 中可视化遥操作 Inspire Hand。

  ```bash
  python scripts/simulation/teleop_inspire_hand_placo.py
  ```

### 双 UR5e 机械臂和 Dynamixel 头部实机

1. **启动遥操作。** 脚本初始化 [`DynamixelHeadController`](xrobotoolkit_teleop/hardware/dynamixel_head_controller.py) 和 [`DualArmURController`](xrobotoolkit_teleop/hardware/dual_arm_ur_controller.py)，启动头部跟踪与机械臂控制循环。

   ```bash
   python scripts/hardware/teleop_dual_ur5e_hardware.py
   ```

2. **将机械臂复位。** 添加 `--reset` 后，`DualArmURController` 会将 UR 机械臂移动到初始位置并初始化 Robotiq 夹爪，完成后退出。

   ```bash
   python scripts/hardware/teleop_dual_ur5e_hardware.py --reset
   ```

3. **查看逆运动学结果。** 添加 `--visualize_placo`，可在遥操作期间通过 Placo 查看逆运动学求解结果。

   ```bash
   python scripts/hardware/teleop_dual_ur5e_hardware.py --visualize_placo
   ```

### ARX R5 实机

运行双 ARX R5 机械臂遥操作示例。

```bash
python scripts/hardware/teleop_dual_arx_r5_hardware.py
```

脚本初始化 [`ARXR5TeleopController`](xrobotoolkit_teleop/hardware/arx_r5_teleop_controller.py)，用于控制两台机械臂及其内置夹爪。

### Galaxea R1 Lite 人形机器人实机

```bash
python scripts/hardware/teleop_r1lite_hardware.py
```

脚本初始化 [`GalaxeaR1LiteTeleopController`](xrobotoolkit_teleop/hardware/galaxea_r1_lite_teleop_controller.py)，通过 ROS 与机器人通信，控制移动底盘和机械臂。

## 数据采集

### 采集遥操作数据

实机示例内置遥操作记录功能，可以采集以下数据并同步各数据流的时间戳。

- 机器人关节状态和末端执行器位姿
- 多个视角的相机数据流
- XR 手柄输入

#### 开始记录

1. 运行一个实机遥操作脚本，例如以下 ARX R5 示例。

   ```bash
   python scripts/hardware/teleop_dual_arx_r5_hardware.py
   ```

2. 第一次按 VR 手柄的 **B 键**开始记录。再次按 **B 键**结束记录并保存文件。
3. 按下**右摇杆**可停止记录并丢弃本次数据。这个按键只处理数据记录，机器人急停应使用实机的安全装置。

#### 数据存放位置

数据保存为 `logs/` 下带时间戳的 `.pkl` 文件。

```text
logs/
├── <robot_name>/
│   └── teleop_log_YYYYMMDD_HHMMSS_<session_id>.pkl
└── <another_robot>/
    ├── teleop_log_YYYYMMDD_HHMMSS_<session_id>.pkl
    └── teleop_log_YYYYMMDD_HHMMSS_<session_id>.pkl
```

### 验证采集的数据

用以下脚本检查数据完整性并查看数据集内容。

```bash
python scripts/misc/test_data_log_analysis.py logs/<robot_name>/teleop_log_YYYYMMDD_HHMMSS_1.pkl
```

脚本会列出数据字段和类型，检查机器人状态及相机图像是否保存成功，并显示样例、统计数据及记录条数。

### 转换为 LeRobot 数据集

训练模仿学习模型时，可参考 [ARX 双臂数据转换脚本](https://github.com/zhigenzhao/openpi/blob/dev/finetuning/examples/arx_r5/arx_dual/convert_dual_arm_data_to_lerobot.py)，将采集数据转换为 [LeRobot](https://github.com/huggingface/lerobot) 格式。标准化格式有助于接入 LeRobot 训练流程、支持不同的模仿学习算法，以及共享数据和复现实验。

## 遥操作指南

### 跟踪模式

系统提供以下跟踪模式，可按任务选择输入源。

| 模式 | 用途与配置 |
| --- | --- |
| 手柄跟踪（默认） | 使用 VR 或 AR 手柄位姿控制机械臂末端，适合精细操作。将 `pose_source` 设为 `left_controller` 或 `right_controller`。支持包含位置和姿态的 6 自由度跟踪，也支持只跟踪位置的 3 自由度模式。 |
| 手部跟踪 | 使用 XR 摄像头估计手部位姿，通过手势控制。 |
| 头部跟踪 | 使用头显位姿控制特定部件，例如人形机器人的头颈，或调整相机朝向。 |
| 动作追踪器 | 使用额外的动作追踪器控制其他连杆，例如控制末端的同时约束肘部位置。通过 `motion_tracker` 配置设备序列号和目标连杆。此模式更适合冗余机械臂，UR5e 等六自由度机械臂通常无需开启。 |

### 手柄按键功能

| 按键 | 功能 |
| --- | --- |
| 左侧握把 `left_grip` | 按住启用左臂遥操作，松开停用。 |
| 右侧握把 `right_grip` | 按住启用右臂遥操作，松开停用。 |
| 左食指扳机 `left_trigger` | 控制左侧夹爪或灵巧手。模拟量 0.0 表示全开，1.0 表示全闭。 |
| 右食指扳机 `right_trigger` | 控制右侧夹爪或灵巧手。模拟量 0.0 表示全开，1.0 表示全闭。 |
| A 键 | 预留给系统功能。 |
| B 键 | 按一次开始记录，再按一次停止并保存。 |
| 左摇杆 | 控制移动机器人的线速度。 |
| 右摇杆 | 控制移动机器人的角速度。 |
| 按下右摇杆 | 停止记录并丢弃本次记录的数据。 |

## 依赖

**XR 输入**

- [`xrobotoolkit_sdk`](https://github.com/XR-Robotics/XRoboToolkit-PC-Service-Pybind) 提供 XRoboToolkit PC Service SDK 的 Python 绑定，采用 MIT 许可证。

**仿真与求解**

- [`mujoco`](https://github.com/google-deepmind/mujoco) 用于机器人仿真，采用 Apache 2.0 许可证。
- [`placo`](https://github.com/rhoban/placo) 用于逆运动学求解，采用 MIT 许可证。

**硬件控制**

- [`dynamixel_sdk`](https://github.com/ROBOTIS-GIT/DynamixelSDK.git) 用于控制 Dynamixel 执行器，采用 Apache 2.0 许可证。
- [`ur_rtde`](https://gitlab.com/sdurobotics/ur_rtde) 用于控制 UR 机械臂并读取其数据，采用 MIT 许可证。
- [ARX R5 SDK](https://github.com/zhigenzhao/R5/tree/dev/python_pkg) 提供 ARX R5 机械臂控制接口。

## 许可证

本项目采用 MIT 许可证，详见 [LICENSE](LICENSE)。
