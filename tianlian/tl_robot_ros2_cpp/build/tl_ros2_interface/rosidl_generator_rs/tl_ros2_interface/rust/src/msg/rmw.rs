#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__MoveCommand() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__MoveCommand__init(msg: *mut MoveCommand) -> bool;
    fn tl_ros2_interface__msg__MoveCommand__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<MoveCommand>, size: usize) -> bool;
    fn tl_ros2_interface__msg__MoveCommand__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<MoveCommand>);
    fn tl_ros2_interface__msg__MoveCommand__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<MoveCommand>, out_seq: *mut rosidl_runtime_rs::Sequence<MoveCommand>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__MoveCommand
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 运动指令
/// 用途：Move action goal 载荷；同时作为 srv 嵌套参数（QueueMotionMoveJ.cmd）。
/// 单位遵循 REP 103：关节角 rad、笛卡尔位置 m、姿态 rad；驱动在边界换算到控制器单位。
/// target_pos_value 定长 14 维（与 SDK tl::MoveCmd::targetPosValue 一致：前 7 位本体、后 7 位外部轴）：
///   coord = 0（关节）：[0..6] 为目标关节角（rad），按轴数填写、其余置 0；
///   coord = 1/2/3（直角/工具/用户）：[0]X(m) [1]Y(m) [2]Z(m) [3]RX(rad) [4]RY(rad) [5]RZ(rad) [6]冗余臂角(rad)；
///   [7..13] 为外部轴点位，单位随外部轴类型，按 SDK 原值透传，几轴填几位、其余置 0。

#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__MoveCommand__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__MoveCommand__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for MoveCommand {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__MoveCommand__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__MoveCommand__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__MoveCommand__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for MoveCommand {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for MoveCommand where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/MoveCommand";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__MoveCommand() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__CartesianPose() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__CartesianPose__init(msg: *mut CartesianPose) -> bool;
    fn tl_ros2_interface__msg__CartesianPose__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CartesianPose>, size: usize) -> bool;
    fn tl_ros2_interface__msg__CartesianPose__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CartesianPose>);
    fn tl_ros2_interface__msg__CartesianPose__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CartesianPose>, out_seq: *mut rosidl_runtime_rs::Sequence<CartesianPose>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__CartesianPose
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 直角坐标系位姿
/// 用途：话题载荷（/tcp_pose 发布）；同时作为 srv 嵌套参数（SetUserCoord.pos）。
/// 单位遵循 REP 103：位置 m、姿态 rad。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CartesianPose {
    /// 时间戳与参考坐标系（/tcp_pose 为 base_link）
    pub header: std_msgs::msg::rmw::Header,

    /// 位置，单位：m
    pub position: geometry_msgs::msg::rmw::Point,

    /// 姿态欧拉角，XYZ 外旋，单位：rad
    pub rpy: geometry_msgs::msg::rmw::Vector3,

    /// 冗余臂角 ψ，单位：rad（6 轴为 0；7 轴无定义时可能为 NaN；逆解约束语义见 Ik.srv；SetUserCoord 未使用）
    pub arm_angle: f64,

}



impl Default for CartesianPose {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__CartesianPose__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__CartesianPose__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CartesianPose {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__CartesianPose__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__CartesianPose__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__CartesianPose__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CartesianPose {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CartesianPose where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/CartesianPose";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__CartesianPose() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ToolParam() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ToolParam__init(msg: *mut ToolParam) -> bool;
    fn tl_ros2_interface__msg__ToolParam__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ToolParam>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ToolParam__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ToolParam>);
    fn tl_ros2_interface__msg__ToolParam__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ToolParam>, out_seq: *mut rosidl_runtime_rs::Sequence<ToolParam>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ToolParam
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 工具参数
/// 用途：仅作 srv 嵌套参数（SetToolParam.param），不发布话题。
/// 单位遵循 REP 103：位置 m、旋转 rad、质量 kg；驱动在边界换算到 SDK 的 mm / 度。

#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ToolParam__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ToolParam__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ToolParam {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ToolParam__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ToolParam__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ToolParam__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ToolParam {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ToolParam where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ToolParam";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ToolParam() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ModbusTCPParam() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ModbusTCPParam__init(msg: *mut ModbusTCPParam) -> bool;
    fn tl_ros2_interface__msg__ModbusTCPParam__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusTCPParam>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ModbusTCPParam__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusTCPParam>);
    fn tl_ros2_interface__msg__ModbusTCPParam__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusTCPParam>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusTCPParam>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ModbusTCPParam
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// Modbus TCP参数
/// 用途：仅作 srv 嵌套参数（经 ModbusMasterParam 用于 ModbusRead / ModbusWrite），不发布话题。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusTCPParam {
    /// 目标 IP
    pub ip: rosidl_runtime_rs::String,

    /// 目标 TCP 端口
    pub port: i32,

}



impl Default for ModbusTCPParam {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ModbusTCPParam__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ModbusTCPParam__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusTCPParam {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusTCPParam__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusTCPParam__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusTCPParam__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusTCPParam {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusTCPParam where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ModbusTCPParam";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ModbusTCPParam() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ModbusRTUParam() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ModbusRTUParam__init(msg: *mut ModbusRTUParam) -> bool;
    fn tl_ros2_interface__msg__ModbusRTUParam__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusRTUParam>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ModbusRTUParam__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusRTUParam>);
    fn tl_ros2_interface__msg__ModbusRTUParam__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusRTUParam>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusRTUParam>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ModbusRTUParam
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// Modbus RTU参数
/// 用途：仅作 srv 嵌套参数（经 ModbusMasterParam 用于 ModbusRead / ModbusWrite），不发布话题。

#[repr(C)]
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
    pub check_bit: rosidl_runtime_rs::String,

}



impl Default for ModbusRTUParam {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ModbusRTUParam__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ModbusRTUParam__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusRTUParam {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusRTUParam__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusRTUParam__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusRTUParam__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusRTUParam {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusRTUParam where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ModbusRTUParam";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ModbusRTUParam() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ModbusMasterParam() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ModbusMasterParam__init(msg: *mut ModbusMasterParam) -> bool;
    fn tl_ros2_interface__msg__ModbusMasterParam__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusMasterParam>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ModbusMasterParam__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusMasterParam>);
    fn tl_ros2_interface__msg__ModbusMasterParam__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusMasterParam>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusMasterParam>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ModbusMasterParam
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// Modbus Master参数
/// 用途：仅作 srv 嵌套参数（ModbusRead / ModbusWrite 请求的 master_param），不发布话题。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusMasterParam {
    /// 通讯类型："TCP" 或 "RTU"（大小写不敏感）
    pub type_: rosidl_runtime_rs::String,

    /// 起始地址标志（对应 SDK startAddress）
    pub start_addr: bool,

    /// type="TCP" 时生效
    pub tcp: super::super::msg::rmw::ModbusTCPParam,

    /// type="RTU" 时生效
    pub rtu: super::super::msg::rmw::ModbusRTUParam,

}



impl Default for ModbusMasterParam {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ModbusMasterParam__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ModbusMasterParam__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusMasterParam {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusMasterParam__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusMasterParam__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ModbusMasterParam__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusMasterParam {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusMasterParam where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ModbusMasterParam";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ModbusMasterParam() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__RobotDHParam() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__RobotDHParam__init(msg: *mut RobotDHParam) -> bool;
    fn tl_ros2_interface__msg__RobotDHParam__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RobotDHParam>, size: usize) -> bool;
    fn tl_ros2_interface__msg__RobotDHParam__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RobotDHParam>);
    fn tl_ros2_interface__msg__RobotDHParam__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RobotDHParam>, out_seq: *mut rosidl_runtime_rs::Sequence<RobotDHParam>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__RobotDHParam
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 机器人DH参数（新SDK: 标准DH参数）
/// 用途：仅作 srv 嵌套参数（GetDHParam.param），不发布话题。
/// 对应 SDK tl::RobotDHParam：alpha[6]/a[6]/theta[6]/d[6]/eulerAngle/mountingAngle
/// 单位遵循 REP 103：角度 rad、长度 m；驱动在边界换算到 SDK 的 deg / mm。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RobotDHParam {
    /// 1-6轴DH参数alpha，数组长度 6，单位：rad
    pub alpha: rosidl_runtime_rs::Sequence<f64>,

    /// 1-6轴DH参数a，数组长度 6，单位：m
    pub a: rosidl_runtime_rs::Sequence<f64>,

    /// 1-6轴DH参数theta，数组长度 6，单位：rad
    pub theta: rosidl_runtime_rs::Sequence<f64>,

    /// 1-6轴DH参数d，数组长度 6，单位：m
    pub d: rosidl_runtime_rs::Sequence<f64>,

    /// 欧拉角模式
    pub euler_angle: i32,

    /// 机器人安装角度，单位：rad
    pub mounting_angle: f64,

}



impl Default for RobotDHParam {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__RobotDHParam__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__RobotDHParam__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RobotDHParam {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__RobotDHParam__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__RobotDHParam__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__RobotDHParam__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RobotDHParam {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RobotDHParam where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/RobotDHParam";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__RobotDHParam() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__RobotJointParam() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__RobotJointParam__init(msg: *mut RobotJointParam) -> bool;
    fn tl_ros2_interface__msg__RobotJointParam__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RobotJointParam>, size: usize) -> bool;
    fn tl_ros2_interface__msg__RobotJointParam__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RobotJointParam>);
    fn tl_ros2_interface__msg__RobotJointParam__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RobotJointParam>, out_seq: *mut rosidl_runtime_rs::Sequence<RobotJointParam>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__RobotJointParam
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 机械臂关节参数
/// 用途：仅作 srv 嵌套参数（GetRobotJointParam.param），不发布话题。
/// 单位遵循 REP 103：角度 rad、转速 rad/s、角加速度 rad/s²；驱动在边界换算到控制器单位。

#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__RobotJointParam__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__RobotJointParam__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RobotJointParam {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__RobotJointParam__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__RobotJointParam__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__RobotJointParam__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RobotJointParam {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RobotJointParam where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/RobotJointParam";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__RobotJointParam() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__JointMonitor() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__JointMonitor__init(msg: *mut JointMonitor) -> bool;
    fn tl_ros2_interface__msg__JointMonitor__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JointMonitor>, size: usize) -> bool;
    fn tl_ros2_interface__msg__JointMonitor__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JointMonitor>);
    fn tl_ros2_interface__msg__JointMonitor__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JointMonitor>, out_seq: *mut rosidl_runtime_rs::Sequence<JointMonitor>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__JointMonitor
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 关节监测（/tl_driver/joint_monitor，默认 2 Hz，joint_monitor_rate 可配，0=关闭）
/// 同一回调内依次查询电流、温度、电压，整帧覆盖，不跨帧复用旧值。
/// 数组定长，元素顺序与关节一致；查询失败或数据不足时缺失元素为 NaN（quiet_NaN）。
/// header.stamp 为本帧查询完成后的采样时刻。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JointMonitor {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// 电机电流，单位：A（SDK 头标 ‰，驱动未换算，沿用现有 ROS 口径）；缺失为 NaN
    pub motor_current: [f64; 7],

    /// 关节温度，单位：°C；缺失为 NaN
    pub temperature: [f64; 7],

    /// 关节电压，单位：V；缺失为 NaN
    pub joint_voltage: [f64; 7],

}



impl Default for JointMonitor {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__JointMonitor__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__JointMonitor__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JointMonitor {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__JointMonitor__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__JointMonitor__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__JointMonitor__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JointMonitor {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JointMonitor where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/JointMonitor";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__JointMonitor() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__LineSpeed() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__LineSpeed__init(msg: *mut LineSpeed) -> bool;
    fn tl_ros2_interface__msg__LineSpeed__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LineSpeed>, size: usize) -> bool;
    fn tl_ros2_interface__msg__LineSpeed__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LineSpeed>);
    fn tl_ros2_interface__msg__LineSpeed__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LineSpeed>, out_seq: *mut rosidl_runtime_rs::Sequence<LineSpeed>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__LineSpeed
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 末端线速度（/tl_driver/line_speed，默认 10 Hz，line_speed_rate 可配）
/// 数据源为控制器 6001 端口的同步查询；单位 m/s。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LineSpeed {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// 末端线速度，单位：m/s；查询失败时该周期不发布，字段保持上一次有效值
    pub line_speed: f64,

}



impl Default for LineSpeed {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__LineSpeed__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__LineSpeed__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LineSpeed {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__LineSpeed__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__LineSpeed__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__LineSpeed__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LineSpeed {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LineSpeed where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/LineSpeed";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__LineSpeed() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ErrorInfo() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ErrorInfo__init(msg: *mut ErrorInfo) -> bool;
    fn tl_ros2_interface__msg__ErrorInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ErrorInfo>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ErrorInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ErrorInfo>);
    fn tl_ros2_interface__msg__ErrorInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ErrorInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ErrorInfo>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ErrorInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 控制器错误/告警（/tl_driver/error_info，事件驱动，不节流）
/// 数据源为控制器 6001 主端口的异步推送（set_receive_error_or_warnning_message_callback）；
/// 每收到一条推送即发布一帧，不在驱动侧做频率限制或去重。
/// message_type / message_code 由控制器原样透传，取值含义见控制器错误码表。
/// header.stamp 为驱动收到推送的时刻；frame_id 留空。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ErrorInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// SDK 回调 messageType
    pub message_type: i32,

    /// SDK 回调 messageCode
    pub message_code: i32,

    /// SDK 回调 message 文本
    pub message: rosidl_runtime_rs::String,

}



impl Default for ErrorInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ErrorInfo__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ErrorInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ErrorInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ErrorInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ErrorInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ErrorInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ErrorInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ErrorInfo where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ErrorInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ErrorInfo() }
  }
}


