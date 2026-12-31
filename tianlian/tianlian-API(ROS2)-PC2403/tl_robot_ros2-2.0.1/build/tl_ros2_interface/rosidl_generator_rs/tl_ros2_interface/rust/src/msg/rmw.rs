#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ArmStatus() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ArmStatus__init(msg: *mut ArmStatus) -> bool;
    fn tl_ros2_interface__msg__ArmStatus__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ArmStatus>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ArmStatus__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ArmStatus>);
    fn tl_ros2_interface__msg__ArmStatus__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ArmStatus>, out_seq: *mut rosidl_runtime_rs::Sequence<ArmStatus>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ArmStatus
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 机械臂运行状态

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ArmStatus {

    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,


    // This member is not documented.
    #[allow(missing_docs)]
    pub run_state: rosidl_runtime_rs::String,

}



impl Default for ArmStatus {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ArmStatus__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ArmStatus__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ArmStatus {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ArmStatus__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ArmStatus__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ArmStatus__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ArmStatus {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ArmStatus where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ArmStatus";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ArmStatus() }
  }
}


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
/// 单位约定（本仓库）：笛卡尔位置一律为 mm —— 由 SDK coord=1 的原始值透传，非 ROS 惯例的 m；
/// 姿态为 rad；关节角为 度。各字段单位见下方行尾注释。
///
/// target_pos_value 为 14 维数组，两种布局由 coord 决定：
///   coord = 0（关节运动）：整组为目标关节角，单位 度。
///   coord = 1/2/3（直角/工具/用户运动）：前 7 位为本体位姿
///     [0]X(mm) [1]Y(mm) [2]Z(mm) [3]RX(rad) [4]RY(rad) [5]RZ(rad) [6]冗余臂角(rad)；
///     后 7 位为外部轴点位（单位随外部轴类型，本仓库未做换算，按 SDK 原值透传），几轴填几位，其余置 0。
///   与 lib/include/cpp/parameter/tl_define.h 中 targetPosValue 的注释（前 7 位本体值、后 7 位外部轴）一致。

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct MoveCommand {
    /// 14 维目标点位：布局与单位见文件头说明
    pub target_pos_value: rosidl_runtime_rs::Sequence<f64>,

    /// 内置点位名（target_pos_type 为内置点位时使用），如 "GP0001"
    pub target_pos_name: rosidl_runtime_rs::String,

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
/// 单位约定：position 为 mm（本仓库笛卡尔位置采用 mm，非 ROS 惯例的 m）；rpy / arm_angle 为 rad

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CartesianPose {

    // This member is not documented.
    #[allow(missing_docs)]
    pub header: std_msgs::msg::rmw::Header,

    /// 单位: mm（x/y/z 均为 mm，SDK coord=1 原值透传）
    pub position: geometry_msgs::msg::rmw::Point,

    /// 单位: rad（绕 X/Y/Z 轴姿态角）
    pub rpy: geometry_msgs::msg::rmw::Vector3,

    /// 单位: rad（冗余臂角）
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
/// 单位约定：x/y/z 与 payload_mass_center_x/y/z 为 mm；payload_mass 为 kg；payload_inertia 为 kg·m²；
/// a/b/c 见对应行尾说明（SDK 头仅写「绕 A/B/C 轴旋转量」，未标注单位）。

#[repr(C)]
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

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusTCPParam {

    // This member is not documented.
    #[allow(missing_docs)]
    pub ip: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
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

#[repr(C)]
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

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusMasterParam {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub start_addr: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tcp: super::super::msg::rmw::ModbusTCPParam,


    // This member is not documented.
    #[allow(missing_docs)]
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

/// 机器人DH参数
/// 单位约定：l1..l20、pitch、sliding_lead_value、uplift_lead_value、spray_distance、sp[3]/tl[3] 为 mm；
/// couple_coe_*、*convertion_ratio*、amplification_ratio、upside_down 无量纲；
/// 其余字段 SDK 头未标注单位，以控制器手册 / 现场核对为准。

#[repr(C)]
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
    pub sp: rosidl_runtime_rs::Sequence<f64>,

    /// 汉禹机型 TL 点 X,Y,Z（长度 3），单位: mm
    pub tl: rosidl_runtime_rs::Sequence<f64>,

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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__JobFileName() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__JobFileName__init(msg: *mut JobFileName) -> bool;
    fn tl_ros2_interface__msg__JobFileName__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JobFileName>, size: usize) -> bool;
    fn tl_ros2_interface__msg__JobFileName__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JobFileName>);
    fn tl_ros2_interface__msg__JobFileName__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JobFileName>, out_seq: *mut rosidl_runtime_rs::Sequence<JobFileName>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__JobFileName
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 作业文件名

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobFileName {

    // This member is not documented.
    #[allow(missing_docs)]
    pub file_name: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

}



impl Default for JobFileName {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__JobFileName__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__JobFileName__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JobFileName {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__JobFileName__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__JobFileName__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__JobFileName__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JobFileName {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JobFileName where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/JobFileName";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__JobFileName() }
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
/// 单位约定：pos_sw_limit / neg_sw_limit 为 度；各转速与额定速度字段为 度/s。

#[repr(C)]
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ObjectInfo() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ObjectInfo__init(msg: *mut ObjectInfo) -> bool;
    fn tl_ros2_interface__msg__ObjectInfo__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ObjectInfo>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ObjectInfo__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ObjectInfo>);
    fn tl_ros2_interface__msg__ObjectInfo__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ObjectInfo>, out_seq: *mut rosidl_runtime_rs::Sequence<ObjectInfo>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ObjectInfo
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// 目标检测结果

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ObjectInfo {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: rosidl_runtime_rs::String,

    /// 目标位置（tl_driver 未接线，单位由发布方定义）
    pub pos: geometry_msgs::msg::rmw::PointStamped,

}



impl Default for ObjectInfo {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ObjectInfo__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ObjectInfo__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ObjectInfo {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ObjectInfo__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ObjectInfo__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ObjectInfo__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ObjectInfo {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ObjectInfo where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ObjectInfo";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ObjectInfo() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ServolMove() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__msg__ServolMove__init(msg: *mut ServolMove) -> bool;
    fn tl_ros2_interface__msg__ServolMove__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ServolMove>, size: usize) -> bool;
    fn tl_ros2_interface__msg__ServolMove__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ServolMove>);
    fn tl_ros2_interface__msg__ServolMove__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ServolMove>, out_seq: *mut rosidl_runtime_rs::Sequence<ServolMove>) -> bool;
}

// Corresponds to tl_ros2_interface__msg__ServolMove
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]

/// ServoL 笛卡尔空间直线伺服运动指令
/// 前置条件：需先调用 open_servoj 打开关节跟踪模式
/// 每次收到该话题消息，节点自动获取当前位姿，插值并 IK 转为关节角后通过 servoj 发送
/// 单位约定：位置为 mm（本仓库采用 mm，非 ROS 惯例的 m）；姿态为 rad

#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ServolMove {
    /// [x, y, z, rx, ry, rz] 目标笛卡尔位姿：x/y/z 单位: mm，rx/ry/rz 单位: rad
    pub target_pose: rosidl_runtime_rs::Sequence<f64>,

    /// 插值步长 单位: mm；相邻插值点之间的最大笛卡尔距离，驱动内默认 2.0（传入 ≤0 时取默认）
    pub step_size: f64,

    /// 坐标系：1=基座标系(Base) 2=工具坐标系(Tool) 3=用户坐标系(User)；target_pose 位置 mm、姿态 rad
    pub coord: i32,

}



impl Default for ServolMove {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__msg__ServolMove__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__msg__ServolMove__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ServolMove {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ServolMove__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ServolMove__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__msg__ServolMove__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ServolMove {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ServolMove where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/msg/ServolMove";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__msg__ServolMove() }
  }
}


