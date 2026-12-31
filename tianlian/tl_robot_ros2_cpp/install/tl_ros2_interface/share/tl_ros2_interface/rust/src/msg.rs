#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to tl_ros2_interface__msg__MoveCommand
/// 运动指令
/// 用途：Move action goal 载荷；同时作为 srv 嵌套参数（QueueMotionMoveJ.cmd）。
/// 单位遵循 REP 103：关节角 rad、笛卡尔位置 m、姿态 rad；驱动在边界换算到控制器单位。
/// target_pos_value 定长 14 维（与 SDK tl::MoveCmd::targetPosValue 一致：前 7 位本体、后 7 位外部轴）：
///   coord = 0（关节）：[0..6] 为目标关节角（rad），按轴数填写、其余置 0；
///   coord = 1/2/3（直角/工具/用户）：[0]X(m) [1]Y(m) [2]Z(m) [3]RX(rad) [4]RY(rad) [5]RZ(rad) [6]冗余臂角(rad)；
///   [7..13] 为外部轴点位，单位随外部轴类型，按 SDK 原值透传，几轴填几位、其余置 0。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveCommand {
    /// 目标点位：布局与单位见文件头
    pub target_pos_value: [f64; 14],

    /// 坐标系：0=关节（rad）1=直角 2=工具 3=用户（1/2/3 时位置 m、姿态 rad）
    pub coord: i32,

    /// 速度：MOVJ 为 %（0<v≤100）；MOVL 为 m/s（0<v≤1）
    pub velocity: f64,

    /// 外部轴同步速度：与 velocity 同口径（MOVJ %；MOVL m/s）
    pub velocity_sync: f64,

    /// 加速度百分比，范围 (0,100]
    pub acc: f64,

    /// 减速度百分比，范围 (0,100]
    pub dec: f64,

    /// 平滑过渡等级：0=精确到达，范围 [0,5]
    pub pl: i32,

    /// 工具坐标系编号
    pub tool_num: i32,

    /// 用户坐标系编号
    pub user_num: i32,

    /// 外部轴是否同步
    pub para_sync: bool,

}



impl Default for MoveCommand {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::MoveCommand::default())
  }
}

impl rosidl_runtime_rs::Message for MoveCommand {
  type RmwMsg = super::msg::rmw::MoveCommand;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_pos_value: msg.target_pos_value,
        coord: msg.coord,
        velocity: msg.velocity,
        velocity_sync: msg.velocity_sync,
        acc: msg.acc,
        dec: msg.dec,
        pl: msg.pl,
        tool_num: msg.tool_num,
        user_num: msg.user_num,
        para_sync: msg.para_sync,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_pos_value: msg.target_pos_value,
      coord: msg.coord,
      velocity: msg.velocity,
      velocity_sync: msg.velocity_sync,
      acc: msg.acc,
      dec: msg.dec,
      pl: msg.pl,
      tool_num: msg.tool_num,
      user_num: msg.user_num,
      para_sync: msg.para_sync,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      target_pos_value: msg.target_pos_value,
      coord: msg.coord,
      velocity: msg.velocity,
      velocity_sync: msg.velocity_sync,
      acc: msg.acc,
      dec: msg.dec,
      pl: msg.pl,
      tool_num: msg.tool_num,
      user_num: msg.user_num,
      para_sync: msg.para_sync,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__CartesianPose
/// 直角坐标系位姿
/// 用途：话题载荷（/tcp_pose 发布）；同时作为 srv 嵌套参数（SetUserCoord.pos）。
/// 单位遵循 REP 103：位置 m、姿态 rad。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CartesianPose {
    /// 时间戳与参考坐标系（/tcp_pose 为 base_link）
    pub header: std_msgs::msg::Header,

    /// 位置，单位：m
    pub position: geometry_msgs::msg::Point,

    /// 姿态欧拉角，XYZ 外旋，单位：rad
    pub rpy: geometry_msgs::msg::Vector3,

    /// 冗余臂角 ψ，单位：rad（6 轴为 0；7 轴无定义时可能为 NaN；逆解约束语义见 Ik.srv；SetUserCoord 未使用）
    pub arm_angle: f64,

}



impl Default for CartesianPose {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::CartesianPose::default())
  }
}

impl rosidl_runtime_rs::Message for CartesianPose {
  type RmwMsg = super::msg::rmw::CartesianPose;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        position: geometry_msgs::msg::Point::into_rmw_message(std::borrow::Cow::Owned(msg.position)).into_owned(),
        rpy: geometry_msgs::msg::Vector3::into_rmw_message(std::borrow::Cow::Owned(msg.rpy)).into_owned(),
        arm_angle: msg.arm_angle,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        position: geometry_msgs::msg::Point::into_rmw_message(std::borrow::Cow::Borrowed(&msg.position)).into_owned(),
        rpy: geometry_msgs::msg::Vector3::into_rmw_message(std::borrow::Cow::Borrowed(&msg.rpy)).into_owned(),
      arm_angle: msg.arm_angle,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      position: geometry_msgs::msg::Point::from_rmw_message(msg.position),
      rpy: geometry_msgs::msg::Vector3::from_rmw_message(msg.rpy),
      arm_angle: msg.arm_angle,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__ToolParam
/// 工具参数
/// 用途：仅作 srv 嵌套参数（SetToolParam.param），不发布话题。
/// 单位遵循 REP 103：位置 m、旋转 rad、质量 kg；驱动在边界换算到 SDK 的 mm / 度。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ToolParam {
    /// 末端工具 X 轴向偏移，单位：m
    pub x: f64,

    /// 末端工具 Y 轴向偏移，单位：m
    pub y: f64,

    /// 末端工具 Z 轴向偏移，单位：m
    pub z: f64,

    /// 绕 A 轴旋转，单位：rad
    pub a: f64,

    /// 绕 B 轴旋转，单位：rad
    pub b: f64,

    /// 绕 C 轴旋转，单位：rad
    pub c: f64,

    /// 负载质量，单位：kg
    pub payload_mass: f64,

    /// 负载惯量（SDK 未标注单位）
    pub payload_inertia: f64,

    /// 负载质心 X，单位：m
    pub payload_mass_center_x: f64,

    /// 负载质心 Y，单位：m
    pub payload_mass_center_y: f64,

    /// 负载质心 Z，单位：m
    pub payload_mass_center_z: f64,

}



impl Default for ToolParam {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ToolParam::default())
  }
}

impl rosidl_runtime_rs::Message for ToolParam {
  type RmwMsg = super::msg::rmw::ToolParam;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        x: msg.x,
        y: msg.y,
        z: msg.z,
        a: msg.a,
        b: msg.b,
        c: msg.c,
        payload_mass: msg.payload_mass,
        payload_inertia: msg.payload_inertia,
        payload_mass_center_x: msg.payload_mass_center_x,
        payload_mass_center_y: msg.payload_mass_center_y,
        payload_mass_center_z: msg.payload_mass_center_z,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      x: msg.x,
      y: msg.y,
      z: msg.z,
      a: msg.a,
      b: msg.b,
      c: msg.c,
      payload_mass: msg.payload_mass,
      payload_inertia: msg.payload_inertia,
      payload_mass_center_x: msg.payload_mass_center_x,
      payload_mass_center_y: msg.payload_mass_center_y,
      payload_mass_center_z: msg.payload_mass_center_z,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      x: msg.x,
      y: msg.y,
      z: msg.z,
      a: msg.a,
      b: msg.b,
      c: msg.c,
      payload_mass: msg.payload_mass,
      payload_inertia: msg.payload_inertia,
      payload_mass_center_x: msg.payload_mass_center_x,
      payload_mass_center_y: msg.payload_mass_center_y,
      payload_mass_center_z: msg.payload_mass_center_z,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__ModbusTCPParam
/// Modbus TCP参数
/// 用途：仅作 srv 嵌套参数（经 ModbusMasterParam 用于 ModbusRead / ModbusWrite），不发布话题。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusTCPParam {
    /// 目标 IP
    pub ip: std::string::String,

    /// 目标 TCP 端口
    pub port: i32,

}



impl Default for ModbusTCPParam {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ModbusTCPParam::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusTCPParam {
  type RmwMsg = super::msg::rmw::ModbusTCPParam;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ip: msg.ip.as_str().into(),
        port: msg.port,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        ip: msg.ip.as_str().into(),
      port: msg.port,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      ip: msg.ip.to_string(),
      port: msg.port,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__ModbusRTUParam
/// Modbus RTU参数
/// 用途：仅作 srv 嵌套参数（经 ModbusMasterParam 用于 ModbusRead / ModbusWrite），不发布话题。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusRTUParam {
    /// 从站 ID
    pub slave_id: i32,

    /// 串口号
    pub port: i32,

    /// 波特率，单位：bit/s
    pub baudrate: i32,

    /// 数据位
    pub data_bit: i32,

    /// 停止位
    pub stop_bit: i32,

    /// 校验方式（字符串，取值由控制器定义）
    pub check_bit: std::string::String,

}



impl Default for ModbusRTUParam {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ModbusRTUParam::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusRTUParam {
  type RmwMsg = super::msg::rmw::ModbusRTUParam;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        slave_id: msg.slave_id,
        port: msg.port,
        baudrate: msg.baudrate,
        data_bit: msg.data_bit,
        stop_bit: msg.stop_bit,
        check_bit: msg.check_bit.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      slave_id: msg.slave_id,
      port: msg.port,
      baudrate: msg.baudrate,
      data_bit: msg.data_bit,
      stop_bit: msg.stop_bit,
        check_bit: msg.check_bit.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      slave_id: msg.slave_id,
      port: msg.port,
      baudrate: msg.baudrate,
      data_bit: msg.data_bit,
      stop_bit: msg.stop_bit,
      check_bit: msg.check_bit.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__msg__ModbusMasterParam
/// Modbus Master参数
/// 用途：仅作 srv 嵌套参数（ModbusRead / ModbusWrite 请求的 master_param），不发布话题。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusMasterParam {
    /// 通讯类型："TCP" 或 "RTU"（大小写不敏感）
    pub type_: std::string::String,

    /// 起始地址标志（对应 SDK startAddress）
    pub start_addr: bool,

    /// type="TCP" 时生效
    pub tcp: super::msg::ModbusTCPParam,

    /// type="RTU" 时生效
    pub rtu: super::msg::ModbusRTUParam,

}



impl Default for ModbusMasterParam {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ModbusMasterParam::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusMasterParam {
  type RmwMsg = super::msg::rmw::ModbusMasterParam;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_.as_str().into(),
        start_addr: msg.start_addr,
        tcp: super::msg::ModbusTCPParam::into_rmw_message(std::borrow::Cow::Owned(msg.tcp)).into_owned(),
        rtu: super::msg::ModbusRTUParam::into_rmw_message(std::borrow::Cow::Owned(msg.rtu)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_.as_str().into(),
      start_addr: msg.start_addr,
        tcp: super::msg::ModbusTCPParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.tcp)).into_owned(),
        rtu: super::msg::ModbusRTUParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.rtu)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      type_: msg.type_.to_string(),
      start_addr: msg.start_addr,
      tcp: super::msg::ModbusTCPParam::from_rmw_message(msg.tcp),
      rtu: super::msg::ModbusRTUParam::from_rmw_message(msg.rtu),
    }
  }
}


// Corresponds to tl_ros2_interface__msg__RobotDHParam
/// 机器人DH参数（新SDK: 标准DH参数）
/// 用途：仅作 srv 嵌套参数（GetDHParam.param），不发布话题。
/// 对应 SDK tl::RobotDHParam：alpha[6]/a[6]/theta[6]/d[6]/eulerAngle/mountingAngle
/// 单位遵循 REP 103：角度 rad、长度 m；驱动在边界换算到 SDK 的 deg / mm。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotDHParam {
    /// 1-6轴DH参数alpha，数组长度 6，单位：rad
    pub alpha: Vec<f64>,

    /// 1-6轴DH参数a，数组长度 6，单位：m
    pub a: Vec<f64>,

    /// 1-6轴DH参数theta，数组长度 6，单位：rad
    pub theta: Vec<f64>,

    /// 1-6轴DH参数d，数组长度 6，单位：m
    pub d: Vec<f64>,

    /// 欧拉角模式
    pub euler_angle: i32,

    /// 机器人安装角度，单位：rad
    pub mounting_angle: f64,

}



impl Default for RobotDHParam {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RobotDHParam::default())
  }
}

impl rosidl_runtime_rs::Message for RobotDHParam {
  type RmwMsg = super::msg::rmw::RobotDHParam;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        alpha: msg.alpha.into(),
        a: msg.a.into(),
        theta: msg.theta.into(),
        d: msg.d.into(),
        euler_angle: msg.euler_angle,
        mounting_angle: msg.mounting_angle,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        alpha: msg.alpha.as_slice().into(),
        a: msg.a.as_slice().into(),
        theta: msg.theta.as_slice().into(),
        d: msg.d.as_slice().into(),
      euler_angle: msg.euler_angle,
      mounting_angle: msg.mounting_angle,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      alpha: msg.alpha
          .into_iter()
          .collect(),
      a: msg.a
          .into_iter()
          .collect(),
      theta: msg.theta
          .into_iter()
          .collect(),
      d: msg.d
          .into_iter()
          .collect(),
      euler_angle: msg.euler_angle,
      mounting_angle: msg.mounting_angle,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__RobotJointParam
/// 机械臂关节参数
/// 用途：仅作 srv 嵌套参数（GetRobotJointParam.param），不发布话题。
/// 单位遵循 REP 103：角度 rad、转速 rad/s、角加速度 rad/s²；驱动在边界换算到控制器单位。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotJointParam {
    /// 减速比
    pub reduction_ratio: f64,

    /// 编码器位数
    pub encoder_resolution: i32,

    /// 正向软限位，单位：rad
    pub pos_sw_limit: f64,

    /// 负向软限位，单位：rad
    pub neg_sw_limit: f64,

    /// 电机额定正转速，单位：rad/s
    pub rated_rot_speed: f64,

    /// 电机额定反转速，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
    pub rated_derot_speed: f64,

    /// 电机最大正转速，单位：rad/s
    pub max_rot_speed: f64,

    /// 电机最大反转速，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
    pub max_derot_speed: f64,

    /// 额定正速度，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
    pub rated_vel: f64,

    /// 额定反速度，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
    pub rated_devel: f64,

    /// 最大加速度，单位：rad/s²
    pub max_acc: f64,

    /// 最大减速度，单位：rad/s²
    pub max_dec: f64,

    /// 模型方向：1=正向，-1=反向
    pub direction: i32,

}



impl Default for RobotJointParam {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::RobotJointParam::default())
  }
}

impl rosidl_runtime_rs::Message for RobotJointParam {
  type RmwMsg = super::msg::rmw::RobotJointParam;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        reduction_ratio: msg.reduction_ratio,
        encoder_resolution: msg.encoder_resolution,
        pos_sw_limit: msg.pos_sw_limit,
        neg_sw_limit: msg.neg_sw_limit,
        rated_rot_speed: msg.rated_rot_speed,
        rated_derot_speed: msg.rated_derot_speed,
        max_rot_speed: msg.max_rot_speed,
        max_derot_speed: msg.max_derot_speed,
        rated_vel: msg.rated_vel,
        rated_devel: msg.rated_devel,
        max_acc: msg.max_acc,
        max_dec: msg.max_dec,
        direction: msg.direction,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      reduction_ratio: msg.reduction_ratio,
      encoder_resolution: msg.encoder_resolution,
      pos_sw_limit: msg.pos_sw_limit,
      neg_sw_limit: msg.neg_sw_limit,
      rated_rot_speed: msg.rated_rot_speed,
      rated_derot_speed: msg.rated_derot_speed,
      max_rot_speed: msg.max_rot_speed,
      max_derot_speed: msg.max_derot_speed,
      rated_vel: msg.rated_vel,
      rated_devel: msg.rated_devel,
      max_acc: msg.max_acc,
      max_dec: msg.max_dec,
      direction: msg.direction,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      reduction_ratio: msg.reduction_ratio,
      encoder_resolution: msg.encoder_resolution,
      pos_sw_limit: msg.pos_sw_limit,
      neg_sw_limit: msg.neg_sw_limit,
      rated_rot_speed: msg.rated_rot_speed,
      rated_derot_speed: msg.rated_derot_speed,
      max_rot_speed: msg.max_rot_speed,
      max_derot_speed: msg.max_derot_speed,
      rated_vel: msg.rated_vel,
      rated_devel: msg.rated_devel,
      max_acc: msg.max_acc,
      max_dec: msg.max_dec,
      direction: msg.direction,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__JointMonitor
/// 关节监测（/tl_driver/joint_monitor，默认 2 Hz，joint_monitor_rate 可配，0=关闭）
/// 同一回调内依次查询电流、温度、电压，整帧覆盖，不跨帧复用旧值。
/// 数组定长，元素顺序与关节一致；查询失败或数据不足时缺失元素为 NaN（quiet_NaN）。
/// header.stamp 为本帧查询完成后的采样时刻。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointMonitor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// 电机电流，单位：A（SDK 头标 ‰，驱动未换算，沿用现有 ROS 口径）；缺失为 NaN
    pub motor_current: [f64; 7],

    /// 关节温度，单位：°C；缺失为 NaN
    pub temperature: [f64; 7],

    /// 关节电压，单位：V；缺失为 NaN
    pub joint_voltage: [f64; 7],

}



impl Default for JointMonitor {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JointMonitor::default())
  }
}

impl rosidl_runtime_rs::Message for JointMonitor {
  type RmwMsg = super::msg::rmw::JointMonitor;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        motor_current: msg.motor_current,
        temperature: msg.temperature,
        joint_voltage: msg.joint_voltage,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
        motor_current: msg.motor_current,
        temperature: msg.temperature,
        joint_voltage: msg.joint_voltage,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      motor_current: msg.motor_current,
      temperature: msg.temperature,
      joint_voltage: msg.joint_voltage,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__LineSpeed
/// 末端线速度（/tl_driver/line_speed，默认 10 Hz，line_speed_rate 可配）
/// 数据源为控制器 6001 端口的同步查询；单位 m/s。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LineSpeed {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// 末端线速度，单位：m/s；查询失败时该周期不发布，字段保持上一次有效值
    pub line_speed: f64,

}



impl Default for LineSpeed {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::LineSpeed::default())
  }
}

impl rosidl_runtime_rs::Message for LineSpeed {
  type RmwMsg = super::msg::rmw::LineSpeed;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        line_speed: msg.line_speed,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      line_speed: msg.line_speed,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      line_speed: msg.line_speed,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__ErrorInfo
/// 控制器错误/告警（/tl_driver/error_info，事件驱动，不节流）
/// 数据源为控制器 6001 主端口的异步推送（set_receive_error_or_warnning_message_callback）；
/// 每收到一条推送即发布一帧，不在驱动侧做频率限制或去重。
/// message_type / message_code 由控制器原样透传，取值含义见控制器错误码表。
/// header.stamp 为驱动收到推送的时刻；frame_id 留空。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ErrorInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// SDK 回调 messageType
    pub message_type: i32,

    /// SDK 回调 messageCode
    pub message_code: i32,

    /// SDK 回调 message 文本
    pub message: std::string::String,

}



impl Default for ErrorInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ErrorInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ErrorInfo {
  type RmwMsg = super::msg::rmw::ErrorInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Owned(msg.header)).into_owned(),
        message_type: msg.message_type,
        message_code: msg.message_code,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        header: std_msgs::msg::Header::into_rmw_message(std::borrow::Cow::Borrowed(&msg.header)).into_owned(),
      message_type: msg.message_type,
      message_code: msg.message_code,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      header: std_msgs::msg::Header::from_rmw_message(msg.header),
      message_type: msg.message_type,
      message_code: msg.message_code,
      message: msg.message.to_string(),
    }
  }
}


