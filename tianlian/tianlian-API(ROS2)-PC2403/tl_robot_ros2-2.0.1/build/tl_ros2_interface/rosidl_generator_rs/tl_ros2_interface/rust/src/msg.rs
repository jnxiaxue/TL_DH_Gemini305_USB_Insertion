#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



// Corresponds to tl_ros2_interface__msg__ArmStatus
/// 机械臂运行状态

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ArmStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::Time,


    // This member is not documented.
    #[allow(missing_docs)]
    pub run_state: std::string::String,

}



impl Default for ArmStatus {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ArmStatus::default())
  }
}

impl rosidl_runtime_rs::Message for ArmStatus {
  type RmwMsg = super::msg::rmw::ArmStatus;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Owned(msg.stamp)).into_owned(),
        run_state: msg.run_state.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        stamp: builtin_interfaces::msg::Time::into_rmw_message(std::borrow::Cow::Borrowed(&msg.stamp)).into_owned(),
        run_state: msg.run_state.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      stamp: builtin_interfaces::msg::Time::from_rmw_message(msg.stamp),
      run_state: msg.run_state.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__msg__MoveCommand
/// 运动指令
/// 单位约定（本仓库）：笛卡尔位置一律为 mm —— 由 SDK coord=1 的原始值透传，非 ROS 惯例的 m；
/// 姿态为 rad；关节角为 度。各字段单位见下方行尾注释。
///
/// target_pos_value 为 14 维数组，两种布局由 coord 决定：
///   coord = 0（关节运动）：整组为目标关节角，单位 度。
///   coord = 1/2/3（直角/工具/用户运动）：前 7 位为本体位姿
///     [0]X(mm) [1]Y(mm) [2]Z(mm) [3]RX(rad) [4]RY(rad) [5]RZ(rad) [6]冗余臂角(rad)；
///     后 7 位为外部轴点位（单位随外部轴类型，本仓库未做换算，按 SDK 原值透传），几轴填几位，其余置 0。
///   与 lib/include/cpp/parameter/tl_define.h 中 targetPosValue 的注释（前 7 位本体值、后 7 位外部轴）一致。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveCommand {
    /// 14 维目标点位：布局与单位见文件头说明
    pub target_pos_value: Vec<f64>,

    /// 内置点位名（target_pos_type 为内置点位时使用），如 "GP0001"
    pub target_pos_name: std::string::String,

    /// 点位类型 PosType：0=自定义数组 1=P 5=系统内置GP点位 6=含外部轴的GE点位
    pub target_pos_type: i32,

    /// 坐标系：0=关节（点位为关节角，单位: 度）1=直角 2=工具 3=用户（1/2/3 时位置 mm、姿态 rad）
    pub coord: i32,

    /// 速度：关节运动(MOVJ) 单位: %（0<velocity≤100）；直角运动(MOVL) 单位: mm/s（0<velocity≤1000）
    pub velocity: f64,

    /// 外部轴同步速度：与 velocity 同口径（关节运动(MOVJ) 单位: %；直角运动(MOVL) 单位: mm/s）；本仓库不对外部轴做换算，按 SDK 原值透传
    pub velocity_sync: f64,

    /// 加速度 单位: %
    pub acc: f64,

    /// 减速度 单位: %
    pub dec: f64,

    /// 平滑过渡(PL) 单位: %
    pub pl: i32,

    /// 提前执行时间（SDK 头未标注单位）
    pub time: i32,

    /// 工具手坐标序号
    pub tool_num: i32,

    /// 用户坐标序号
    pub user_num: i32,

    /// 变量类型：0=一级(P/GP) 1=二级(P[I001]/GP[I001])
    pub posidtype: i32,

    /// 形态
    pub configuration: i32,

    /// MOVCA 指令使用：0=姿态不变 1=六轴不转 2=六轴旋转
    pub spin: i32,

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
        target_pos_value: msg.target_pos_value.into(),
        target_pos_name: msg.target_pos_name.as_str().into(),
        target_pos_type: msg.target_pos_type,
        coord: msg.coord,
        velocity: msg.velocity,
        velocity_sync: msg.velocity_sync,
        acc: msg.acc,
        dec: msg.dec,
        pl: msg.pl,
        time: msg.time,
        tool_num: msg.tool_num,
        user_num: msg.user_num,
        posidtype: msg.posidtype,
        configuration: msg.configuration,
        spin: msg.spin,
        para_sync: msg.para_sync,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_pos_value: msg.target_pos_value.as_slice().into(),
        target_pos_name: msg.target_pos_name.as_str().into(),
      target_pos_type: msg.target_pos_type,
      coord: msg.coord,
      velocity: msg.velocity,
      velocity_sync: msg.velocity_sync,
      acc: msg.acc,
      dec: msg.dec,
      pl: msg.pl,
      time: msg.time,
      tool_num: msg.tool_num,
      user_num: msg.user_num,
      posidtype: msg.posidtype,
      configuration: msg.configuration,
      spin: msg.spin,
      para_sync: msg.para_sync,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      target_pos_value: msg.target_pos_value
          .into_iter()
          .collect(),
      target_pos_name: msg.target_pos_name.to_string(),
      target_pos_type: msg.target_pos_type,
      coord: msg.coord,
      velocity: msg.velocity,
      velocity_sync: msg.velocity_sync,
      acc: msg.acc,
      dec: msg.dec,
      pl: msg.pl,
      time: msg.time,
      tool_num: msg.tool_num,
      user_num: msg.user_num,
      posidtype: msg.posidtype,
      configuration: msg.configuration,
      spin: msg.spin,
      para_sync: msg.para_sync,
    }
  }
}


// Corresponds to tl_ros2_interface__msg__CartesianPose
/// 直角坐标系位姿
/// 单位约定：position 为 mm（本仓库笛卡尔位置采用 mm，非 ROS 惯例的 m）；rpy / arm_angle 为 rad

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CartesianPose {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::Header,

    /// 单位: mm（x/y/z 均为 mm，SDK coord=1 原值透传）
    pub position: geometry_msgs::msg::Point,

    /// 单位: rad（绕 X/Y/Z 轴姿态角）
    pub rpy: geometry_msgs::msg::Vector3,

    /// 单位: rad（冗余臂角）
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
/// 单位约定：x/y/z 与 payload_mass_center_x/y/z 为 mm；payload_mass 为 kg；payload_inertia 为 kg·m²；
/// a/b/c 见对应行尾说明（SDK 头仅写「绕 A/B/C 轴旋转量」，未标注单位）。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ToolParam {
    /// 单位: mm（工具 X 轴偏移量）
    pub x: f64,

    /// 单位: mm（工具 Y 轴偏移量）
    pub y: f64,

    /// 单位: mm（工具 Z 轴偏移量）
    pub z: f64,

    /// 绕 A 轴旋转量：现文档标 度，SDK 头未标注（现场核对后再定稿）
    pub a: f64,

    /// 绕 B 轴旋转量：现文档标 度，SDK 头未标注（现场核对后再定稿）
    pub b: f64,

    /// 绕 C 轴旋转量：现文档标 度，SDK 头未标注（现场核对后再定稿）
    pub c: f64,

    /// 单位: kg（负载质量）
    pub payload_mass: f64,

    /// 单位: kg·m²（负载惯量）
    pub payload_inertia: f64,

    /// 单位: mm（负载质心 X）
    pub payload_mass_center_x: f64,

    /// 单位: mm（负载质心 Y）
    pub payload_mass_center_y: f64,

    /// 单位: mm（负载质心 Z）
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

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusTCPParam {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ip: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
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

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusRTUParam {

    // This member is not documented.
    #[allow(missing_docs)]
    pub slave_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub port: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub baudrate: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data_bit: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stop_bit: i32,


    // This member is not documented.
    #[allow(missing_docs)]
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

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusMasterParam {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub start_addr: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tcp: super::msg::ModbusTCPParam,


    // This member is not documented.
    #[allow(missing_docs)]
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
/// 机器人DH参数
/// 单位约定：l1..l20、pitch、sliding_lead_value、uplift_lead_value、spray_distance、sp[3]/tl[3] 为 mm；
/// couple_coe_*、*convertion_ratio*、amplification_ratio、upside_down 无量纲；
/// 其余字段 SDK 头未标注单位，以控制器手册 / 现场核对为准。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotDHParam {
    /// 单位: mm（DH / 连杆长度参数）
    pub l1: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l2: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l3: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l4: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l5: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l6: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l7: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l8: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l9: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l10: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l11: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l12: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l13: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l14: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l15: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l16: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l17: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l18: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l19: f64,

    /// 单位: mm（DH / 连杆长度参数）
    pub l20: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_1_2: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_2_3: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_3_2: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_3_4: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_4_5: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_4_6: f64,

    /// 无量纲（耦合系数）
    pub couple_coe_5_6: f64,

    /// 动态限位上限（SDK 头未标注单位）
    pub dynamic_limit_max: f64,

    /// 动态限位下限（SDK 头未标注单位）
    pub dynamic_limit_min: f64,

    /// 单位: mm（螺距）
    pub pitch: f64,

    /// 单位: mm（滑动电动缸导程，酒槽机型用）
    pub sliding_lead_value: f64,

    /// 单位: mm（顶升电动缸导程，酒槽机型用）
    pub uplift_lead_value: f64,

    /// 单位: mm（喷料距离，酒槽机型用）
    pub spray_distance: f64,

    /// 3轴方向（SDK 头未标注单位）
    pub three_axis_direction: f64,

    /// 五轴方向（SDK 头未标注单位）
    pub five_axis_direction: f64,

    /// 无量纲（转换比）
    pub two_axis_convertion_ratio: f64,

    /// 无量纲（转换比）
    pub three_axis_convertion_ratio: f64,

    /// 无量纲（放大比）
    pub amplification_ratio: f64,

    /// 无量纲（转换比）
    pub convertion_ratio_x: f64,

    /// 无量纲（转换比）
    pub convertion_ratio_y: f64,

    /// 无量纲（转换比）
    pub convertion_ratio_z: f64,

    /// 无量纲（转换比，五轴混动）
    pub convertion_ratio_j1: f64,

    /// 无量纲（转换比，五轴混动）
    pub convertion_ratio_j2: f64,

    /// 无量纲（转换比，五轴混动）
    pub convertion_ratio_j3: f64,

    /// 无量纲（是否倒装：0/1）
    pub upside_down: i32,

    /// 汉禹(HanYu)机型参数 PC（SDK 头未标注单位）
    pub pc: f64,

    /// 汉禹机型 SP 点 X,Y,Z（长度 3），单位: mm
    pub sp: Vec<f64>,

    /// 汉禹机型 TL 点 X,Y,Z（长度 3），单位: mm
    pub tl: Vec<f64>,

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
        l1: msg.l1,
        l2: msg.l2,
        l3: msg.l3,
        l4: msg.l4,
        l5: msg.l5,
        l6: msg.l6,
        l7: msg.l7,
        l8: msg.l8,
        l9: msg.l9,
        l10: msg.l10,
        l11: msg.l11,
        l12: msg.l12,
        l13: msg.l13,
        l14: msg.l14,
        l15: msg.l15,
        l16: msg.l16,
        l17: msg.l17,
        l18: msg.l18,
        l19: msg.l19,
        l20: msg.l20,
        couple_coe_1_2: msg.couple_coe_1_2,
        couple_coe_2_3: msg.couple_coe_2_3,
        couple_coe_3_2: msg.couple_coe_3_2,
        couple_coe_3_4: msg.couple_coe_3_4,
        couple_coe_4_5: msg.couple_coe_4_5,
        couple_coe_4_6: msg.couple_coe_4_6,
        couple_coe_5_6: msg.couple_coe_5_6,
        dynamic_limit_max: msg.dynamic_limit_max,
        dynamic_limit_min: msg.dynamic_limit_min,
        pitch: msg.pitch,
        sliding_lead_value: msg.sliding_lead_value,
        uplift_lead_value: msg.uplift_lead_value,
        spray_distance: msg.spray_distance,
        three_axis_direction: msg.three_axis_direction,
        five_axis_direction: msg.five_axis_direction,
        two_axis_convertion_ratio: msg.two_axis_convertion_ratio,
        three_axis_convertion_ratio: msg.three_axis_convertion_ratio,
        amplification_ratio: msg.amplification_ratio,
        convertion_ratio_x: msg.convertion_ratio_x,
        convertion_ratio_y: msg.convertion_ratio_y,
        convertion_ratio_z: msg.convertion_ratio_z,
        convertion_ratio_j1: msg.convertion_ratio_j1,
        convertion_ratio_j2: msg.convertion_ratio_j2,
        convertion_ratio_j3: msg.convertion_ratio_j3,
        upside_down: msg.upside_down,
        pc: msg.pc,
        sp: msg.sp.into(),
        tl: msg.tl.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      l1: msg.l1,
      l2: msg.l2,
      l3: msg.l3,
      l4: msg.l4,
      l5: msg.l5,
      l6: msg.l6,
      l7: msg.l7,
      l8: msg.l8,
      l9: msg.l9,
      l10: msg.l10,
      l11: msg.l11,
      l12: msg.l12,
      l13: msg.l13,
      l14: msg.l14,
      l15: msg.l15,
      l16: msg.l16,
      l17: msg.l17,
      l18: msg.l18,
      l19: msg.l19,
      l20: msg.l20,
      couple_coe_1_2: msg.couple_coe_1_2,
      couple_coe_2_3: msg.couple_coe_2_3,
      couple_coe_3_2: msg.couple_coe_3_2,
      couple_coe_3_4: msg.couple_coe_3_4,
      couple_coe_4_5: msg.couple_coe_4_5,
      couple_coe_4_6: msg.couple_coe_4_6,
      couple_coe_5_6: msg.couple_coe_5_6,
      dynamic_limit_max: msg.dynamic_limit_max,
      dynamic_limit_min: msg.dynamic_limit_min,
      pitch: msg.pitch,
      sliding_lead_value: msg.sliding_lead_value,
      uplift_lead_value: msg.uplift_lead_value,
      spray_distance: msg.spray_distance,
      three_axis_direction: msg.three_axis_direction,
      five_axis_direction: msg.five_axis_direction,
      two_axis_convertion_ratio: msg.two_axis_convertion_ratio,
      three_axis_convertion_ratio: msg.three_axis_convertion_ratio,
      amplification_ratio: msg.amplification_ratio,
      convertion_ratio_x: msg.convertion_ratio_x,
      convertion_ratio_y: msg.convertion_ratio_y,
      convertion_ratio_z: msg.convertion_ratio_z,
      convertion_ratio_j1: msg.convertion_ratio_j1,
      convertion_ratio_j2: msg.convertion_ratio_j2,
      convertion_ratio_j3: msg.convertion_ratio_j3,
      upside_down: msg.upside_down,
      pc: msg.pc,
        sp: msg.sp.as_slice().into(),
        tl: msg.tl.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      l1: msg.l1,
      l2: msg.l2,
      l3: msg.l3,
      l4: msg.l4,
      l5: msg.l5,
      l6: msg.l6,
      l7: msg.l7,
      l8: msg.l8,
      l9: msg.l9,
      l10: msg.l10,
      l11: msg.l11,
      l12: msg.l12,
      l13: msg.l13,
      l14: msg.l14,
      l15: msg.l15,
      l16: msg.l16,
      l17: msg.l17,
      l18: msg.l18,
      l19: msg.l19,
      l20: msg.l20,
      couple_coe_1_2: msg.couple_coe_1_2,
      couple_coe_2_3: msg.couple_coe_2_3,
      couple_coe_3_2: msg.couple_coe_3_2,
      couple_coe_3_4: msg.couple_coe_3_4,
      couple_coe_4_5: msg.couple_coe_4_5,
      couple_coe_4_6: msg.couple_coe_4_6,
      couple_coe_5_6: msg.couple_coe_5_6,
      dynamic_limit_max: msg.dynamic_limit_max,
      dynamic_limit_min: msg.dynamic_limit_min,
      pitch: msg.pitch,
      sliding_lead_value: msg.sliding_lead_value,
      uplift_lead_value: msg.uplift_lead_value,
      spray_distance: msg.spray_distance,
      three_axis_direction: msg.three_axis_direction,
      five_axis_direction: msg.five_axis_direction,
      two_axis_convertion_ratio: msg.two_axis_convertion_ratio,
      three_axis_convertion_ratio: msg.three_axis_convertion_ratio,
      amplification_ratio: msg.amplification_ratio,
      convertion_ratio_x: msg.convertion_ratio_x,
      convertion_ratio_y: msg.convertion_ratio_y,
      convertion_ratio_z: msg.convertion_ratio_z,
      convertion_ratio_j1: msg.convertion_ratio_j1,
      convertion_ratio_j2: msg.convertion_ratio_j2,
      convertion_ratio_j3: msg.convertion_ratio_j3,
      upside_down: msg.upside_down,
      pc: msg.pc,
      sp: msg.sp
          .into_iter()
          .collect(),
      tl: msg.tl
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__msg__JobFileName
/// 作业文件名

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobFileName {

    // This member is not documented.
    #[allow(missing_docs)]
    pub file_name: Vec<std::string::String>,

}



impl Default for JobFileName {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::JobFileName::default())
  }
}

impl rosidl_runtime_rs::Message for JobFileName {
  type RmwMsg = super::msg::rmw::JobFileName;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        file_name: msg.file_name
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        file_name: msg.file_name
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      file_name: msg.file_name
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__msg__RobotJointParam
/// 机械臂关节参数
/// 单位约定：pos_sw_limit / neg_sw_limit 为 度；各转速与额定速度字段为 度/s。

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotJointParam {
    /// 无量纲（减速比）
    pub reduction_ratio: f64,

    /// 编码器位数
    pub encoder_resolution: i32,

    /// 单位: 度（轴正限位）
    pub pos_sw_limit: f64,

    /// 单位: 度（轴反限位）
    pub neg_sw_limit: f64,

    /// 单位: 度/s（电机额定正转速）
    pub rated_rot_speed: f64,

    /// 单位: 度/s（电机额定反转速）
    pub rated_derot_speed: f64,

    /// 单位: 度/s（电机最大正转速）
    pub max_rot_speed: f64,

    /// 单位: 度/s（电机最大反转速）
    pub max_derot_speed: f64,

    /// 单位: 度/s（额定正速度）
    pub rated_vel: f64,

    /// 单位: 度/s（额定反速度）
    pub rated_devel: f64,

    /// 最大加速度（SDK 头未标注单位）
    pub max_acc: f64,

    /// 最大减速度（SDK 头未标注单位）
    pub max_dec: f64,

    /// 模型方向：1=正向 -1=反向（无量纲）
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


// Corresponds to tl_ros2_interface__msg__ObjectInfo
/// 目标检测结果

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ObjectInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: std::string::String,

    /// 目标位置（tl_driver 未接线，单位由发布方定义）
    pub pos: geometry_msgs::msg::PointStamped,

}



impl Default for ObjectInfo {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ObjectInfo::default())
  }
}

impl rosidl_runtime_rs::Message for ObjectInfo {
  type RmwMsg = super::msg::rmw::ObjectInfo;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_.as_str().into(),
        pos: geometry_msgs::msg::PointStamped::into_rmw_message(std::borrow::Cow::Owned(msg.pos)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_.as_str().into(),
        pos: geometry_msgs::msg::PointStamped::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pos)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      type_: msg.type_.to_string(),
      pos: geometry_msgs::msg::PointStamped::from_rmw_message(msg.pos),
    }
  }
}


// Corresponds to tl_ros2_interface__msg__ServolMove
/// ServoL 笛卡尔空间直线伺服运动指令
/// 前置条件：需先调用 open_servoj 打开关节跟踪模式
/// 每次收到该话题消息，节点自动获取当前位姿，插值并 IK 转为关节角后通过 servoj 发送
/// 单位约定：位置为 mm（本仓库采用 mm，非 ROS 惯例的 m）；姿态为 rad

#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ServolMove {
    /// [x, y, z, rx, ry, rz] 目标笛卡尔位姿：x/y/z 单位: mm，rx/ry/rz 单位: rad
    pub target_pose: Vec<f64>,

    /// 插值步长 单位: mm；相邻插值点之间的最大笛卡尔距离，驱动内默认 2.0（传入 ≤0 时取默认）
    pub step_size: f64,

    /// 坐标系：1=基座标系(Base) 2=工具坐标系(Tool) 3=用户坐标系(User)；target_pose 位置 mm、姿态 rad
    pub coord: i32,

}



impl Default for ServolMove {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::msg::rmw::ServolMove::default())
  }
}

impl rosidl_runtime_rs::Message for ServolMove {
  type RmwMsg = super::msg::rmw::ServolMove;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_pose: msg.target_pose.into(),
        step_size: msg.step_size,
        coord: msg.coord,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        target_pose: msg.target_pose.as_slice().into(),
      step_size: msg.step_size,
      coord: msg.coord,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      target_pose: msg.target_pose
          .into_iter()
          .collect(),
      step_size: msg.step_size,
      coord: msg.coord,
    }
  }
}


