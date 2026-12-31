#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetSpeed_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetSpeed_Request__init(msg: *mut SetSpeed_Request) -> bool;
    fn tl_ros2_interface__srv__SetSpeed_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetSpeed_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetSpeed_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetSpeed_Request>);
    fn tl_ros2_interface__srv__SetSpeed_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetSpeed_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetSpeed_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetSpeed_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetSpeed_Request {
    /// 全局运行速度，单位：%（0<speed≤100）
    pub speed: f64,

}



impl Default for SetSpeed_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetSpeed_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetSpeed_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetSpeed_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetSpeed_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetSpeed_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetSpeed_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetSpeed_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetSpeed_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetSpeed_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetSpeed_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetSpeed_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetSpeed_Response__init(msg: *mut SetSpeed_Response) -> bool;
    fn tl_ros2_interface__srv__SetSpeed_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetSpeed_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetSpeed_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetSpeed_Response>);
    fn tl_ros2_interface__srv__SetSpeed_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetSpeed_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetSpeed_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetSpeed_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetSpeed_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetSpeed_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetSpeed_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetSpeed_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetSpeed_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetSpeed_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetSpeed_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetSpeed_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetSpeed_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetSpeed_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetSpeed_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetSpeed_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetSpeed_Request__init(msg: *mut GetSpeed_Request) -> bool;
    fn tl_ros2_interface__srv__GetSpeed_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetSpeed_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetSpeed_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetSpeed_Request>);
    fn tl_ros2_interface__srv__GetSpeed_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetSpeed_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetSpeed_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetSpeed_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSpeed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetSpeed_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetSpeed_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetSpeed_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetSpeed_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetSpeed_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetSpeed_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetSpeed_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetSpeed_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetSpeed_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetSpeed_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetSpeed_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetSpeed_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetSpeed_Response__init(msg: *mut GetSpeed_Response) -> bool;
    fn tl_ros2_interface__srv__GetSpeed_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetSpeed_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetSpeed_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetSpeed_Response>);
    fn tl_ros2_interface__srv__GetSpeed_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetSpeed_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetSpeed_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetSpeed_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 全局运行速度，单位：%（0<speed≤100）
    pub speed: f64,

}



impl Default for GetSpeed_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetSpeed_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetSpeed_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetSpeed_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetSpeed_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetSpeed_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetSpeed_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetSpeed_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetSpeed_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetSpeed_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetSpeed_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetArmStatus_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetArmStatus_Request__init(msg: *mut GetArmStatus_Request) -> bool;
    fn tl_ros2_interface__srv__GetArmStatus_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetArmStatus_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetArmStatus_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetArmStatus_Request>);
    fn tl_ros2_interface__srv__GetArmStatus_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetArmStatus_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetArmStatus_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetArmStatus_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetArmStatus_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetArmStatus_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetArmStatus_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetArmStatus_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetArmStatus_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetArmStatus_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetArmStatus_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetArmStatus_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetArmStatus_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetArmStatus_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetArmStatus_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetArmStatus_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetArmStatus_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetArmStatus_Response__init(msg: *mut GetArmStatus_Response) -> bool;
    fn tl_ros2_interface__srv__GetArmStatus_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetArmStatus_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetArmStatus_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetArmStatus_Response>);
    fn tl_ros2_interface__srv__GetArmStatus_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetArmStatus_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetArmStatus_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetArmStatus_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetArmStatus_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// "STOP" / "PAUSE" / "RUNNING" / "UNKNOWN"；查询失败时 success=false 且 run_state="UNKNOWN"
    pub run_state: rosidl_runtime_rs::String,

}



impl Default for GetArmStatus_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetArmStatus_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetArmStatus_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetArmStatus_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetArmStatus_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetArmStatus_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetArmStatus_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetArmStatus_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetArmStatus_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetArmStatus_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetArmStatus_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Fk_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__Fk_Request__init(msg: *mut Fk_Request) -> bool;
    fn tl_ros2_interface__srv__Fk_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Fk_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__Fk_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Fk_Request>);
    fn tl_ros2_interface__srv__Fk_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Fk_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<Fk_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__Fk_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Fk_Request {
    /// 输出位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
    pub frame: i32,

    /// 关节角，6 或 7 元素（不少于本体轴数，rad；6 轴第 7 位为外部轴，本地模型忽略）
    pub joints: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for Fk_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__Fk_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__Fk_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Fk_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Fk_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Fk_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Fk_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Fk_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Fk_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/Fk_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Fk_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Fk_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__Fk_Response__init(msg: *mut Fk_Response) -> bool;
    fn tl_ros2_interface__srv__Fk_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Fk_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__Fk_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Fk_Response>);
    fn tl_ros2_interface__srv__Fk_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Fk_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<Fk_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__Fk_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Fk_Response {
    /// 0=OK；-1=参数/模型非法；-2=未连接
    pub status: i32,

    /// 成功/失败描述
    pub message: rosidl_runtime_rs::String,

    /// TCP 位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，6 轴为 0，7 轴 ψ 无定义时为 NaN）
    pub pose: super::super::msg::rmw::CartesianPose,

}



impl Default for Fk_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__Fk_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__Fk_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Fk_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Fk_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Fk_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Fk_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Fk_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Fk_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/Fk_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Fk_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Ik_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__Ik_Request__init(msg: *mut Ik_Request) -> bool;
    fn tl_ros2_interface__srv__Ik_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Ik_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__Ik_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Ik_Request>);
    fn tl_ros2_interface__srv__Ik_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Ik_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<Ik_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__Ik_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Ik_Request {
    /// 输入位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
    pub frame: i32,

    /// 目标位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，7 轴硬约束，6 轴忽略）
    pub pose: super::super::msg::rmw::CartesianPose,

    /// 形态（0=默认/自动；1~8 指定分支）
    pub form: i32,

    /// 逆解参考关节角（rad，必填；6 或 7 元素，不少于本体轴数）
    pub reference_pos: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for Ik_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__Ik_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__Ik_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Ik_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Ik_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Ik_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Ik_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Ik_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Ik_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/Ik_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Ik_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Ik_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__Ik_Response__init(msg: *mut Ik_Response) -> bool;
    fn tl_ros2_interface__srv__Ik_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Ik_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__Ik_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Ik_Response>);
    fn tl_ros2_interface__srv__Ik_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Ik_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<Ik_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__Ik_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Ik_Response {
    /// 求解状态：0=OK 1=SINGULAR_WRIST 2=SINGULAR_ELBOW 3=SINGULAR_SHOULDER 4=SINGULAR_ARM_ANGLE 5=BRANCH_SWITCHED（0~5 均成功）；6=UNREACHABLE 7=NO_SOLUTION 8=LIMIT_EXCEEDED 9=NOT_CONVERGED；-1=参数/模型非法 -2=未连接
    pub status: i32,

    /// 状态描述（含失败原因）
    pub message: rosidl_runtime_rs::String,

    /// 解算关节角（rad，定长 7；失败时为 NaN；6 轴第 7 位为 0）
    pub joints: [f64; 7],

}



impl Default for Ik_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__Ik_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__Ik_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Ik_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Ik_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Ik_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Ik_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Ik_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Ik_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/Ik_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Ik_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Jogging_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__Jogging_Request__init(msg: *mut Jogging_Request) -> bool;
    fn tl_ros2_interface__srv__Jogging_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Jogging_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__Jogging_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Jogging_Request>);
    fn tl_ros2_interface__srv__Jogging_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Jogging_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<Jogging_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__Jogging_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Jogging_Request {
    /// 关节轴序号
    pub axis: i32,

    /// true=正方向，false=负方向
    pub direction: bool,

}



impl Default for Jogging_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__Jogging_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__Jogging_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Jogging_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Jogging_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Jogging_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Jogging_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Jogging_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Jogging_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/Jogging_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Jogging_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Jogging_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__Jogging_Response__init(msg: *mut Jogging_Response) -> bool;
    fn tl_ros2_interface__srv__Jogging_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Jogging_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__Jogging_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Jogging_Response>);
    fn tl_ros2_interface__srv__Jogging_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Jogging_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<Jogging_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__Jogging_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Jogging_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for Jogging_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__Jogging_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__Jogging_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Jogging_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Jogging_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Jogging_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__Jogging_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Jogging_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Jogging_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/Jogging_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__Jogging_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDragMode_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetDragMode_Request__init(msg: *mut SetDragMode_Request) -> bool;
    fn tl_ros2_interface__srv__SetDragMode_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetDragMode_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetDragMode_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetDragMode_Request>);
    fn tl_ros2_interface__srv__SetDragMode_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetDragMode_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetDragMode_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetDragMode_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDragMode_Request {
    /// 拖拽方式：0=无（关闭）1=力矩模式 2=位置模式；其余值返回失败
    pub mode: i32,

}



impl Default for SetDragMode_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetDragMode_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetDragMode_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetDragMode_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDragMode_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDragMode_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDragMode_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetDragMode_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetDragMode_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetDragMode_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDragMode_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDragMode_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetDragMode_Response__init(msg: *mut SetDragMode_Response) -> bool;
    fn tl_ros2_interface__srv__SetDragMode_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetDragMode_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetDragMode_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetDragMode_Response>);
    fn tl_ros2_interface__srv__SetDragMode_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetDragMode_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetDragMode_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetDragMode_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDragMode_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetDragMode_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetDragMode_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetDragMode_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetDragMode_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDragMode_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDragMode_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDragMode_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetDragMode_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetDragMode_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetDragMode_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDragMode_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetTeachType_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetTeachType_Request__init(msg: *mut SetTeachType_Request) -> bool;
    fn tl_ros2_interface__srv__SetTeachType_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetTeachType_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetTeachType_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetTeachType_Request>);
    fn tl_ros2_interface__srv__SetTeachType_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetTeachType_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetTeachType_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetTeachType_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetTeachType_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: i32,

}



impl Default for SetTeachType_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetTeachType_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetTeachType_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetTeachType_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetTeachType_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetTeachType_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetTeachType_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetTeachType_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetTeachType_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetTeachType_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetTeachType_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetTeachType_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetTeachType_Response__init(msg: *mut SetTeachType_Response) -> bool;
    fn tl_ros2_interface__srv__SetTeachType_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetTeachType_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetTeachType_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetTeachType_Response>);
    fn tl_ros2_interface__srv__SetTeachType_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetTeachType_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetTeachType_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetTeachType_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetTeachType_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetTeachType_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetTeachType_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetTeachType_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetTeachType_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetTeachType_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetTeachType_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetTeachType_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetTeachType_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetTeachType_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetTeachType_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetTeachType_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetTeachType_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetTeachType_Request__init(msg: *mut GetTeachType_Request) -> bool;
    fn tl_ros2_interface__srv__GetTeachType_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetTeachType_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetTeachType_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetTeachType_Request>);
    fn tl_ros2_interface__srv__GetTeachType_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetTeachType_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetTeachType_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetTeachType_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetTeachType_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetTeachType_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetTeachType_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetTeachType_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetTeachType_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetTeachType_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetTeachType_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetTeachType_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetTeachType_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetTeachType_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetTeachType_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetTeachType_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetTeachType_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetTeachType_Response__init(msg: *mut GetTeachType_Response) -> bool;
    fn tl_ros2_interface__srv__GetTeachType_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetTeachType_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetTeachType_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetTeachType_Response>);
    fn tl_ros2_interface__srv__GetTeachType_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetTeachType_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetTeachType_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetTeachType_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetTeachType_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for GetTeachType_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetTeachType_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetTeachType_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetTeachType_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetTeachType_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetTeachType_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetTeachType_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetTeachType_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetTeachType_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetTeachType_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetTeachType_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackSave_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__TrackSave_Request__init(msg: *mut TrackSave_Request) -> bool;
    fn tl_ros2_interface__srv__TrackSave_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TrackSave_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__TrackSave_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TrackSave_Request>);
    fn tl_ros2_interface__srv__TrackSave_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TrackSave_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<TrackSave_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__TrackSave_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackSave_Request {
    /// 轨迹名称
    pub traj_name: rosidl_runtime_rs::String,

}



impl Default for TrackSave_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__TrackSave_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__TrackSave_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TrackSave_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackSave_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackSave_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackSave_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TrackSave_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TrackSave_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/TrackSave_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackSave_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackSave_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__TrackSave_Response__init(msg: *mut TrackSave_Response) -> bool;
    fn tl_ros2_interface__srv__TrackSave_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TrackSave_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__TrackSave_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TrackSave_Response>);
    fn tl_ros2_interface__srv__TrackSave_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TrackSave_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<TrackSave_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__TrackSave_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackSave_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for TrackSave_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__TrackSave_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__TrackSave_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TrackSave_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackSave_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackSave_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackSave_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TrackSave_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TrackSave_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/TrackSave_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackSave_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryPlayback_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init(msg: *mut DragTrajectoryPlayback_Request) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Request>);
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryPlayback_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryPlayback_Request {
    /// 控制器内轨迹文件名，如 "traj_test.txt"
    pub trajectory_name: rosidl_runtime_rs::String,

    /// 回放速度百分比，范围 [1, 100]
    pub velocity: i32,

}



impl Default for DragTrajectoryPlayback_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DragTrajectoryPlayback_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryPlayback_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DragTrajectoryPlayback_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/DragTrajectoryPlayback_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryPlayback_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryPlayback_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init(msg: *mut DragTrajectoryPlayback_Response) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Response>);
    fn tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryPlayback_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryPlayback_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryPlayback_Response {
    /// true = 指令已被控制器接受（不代表回放结束）
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for DragTrajectoryPlayback_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DragTrajectoryPlayback_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryPlayback_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DragTrajectoryPlayback_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/DragTrajectoryPlayback_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryPlayback_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryDelete_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Request__init(msg: *mut DragTrajectoryDelete_Request) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Request>);
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryDelete_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryDelete_Request {
    /// 控制器内轨迹文件名，如 "traj_test.txt"
    pub trajectory_name: rosidl_runtime_rs::String,

}



impl Default for DragTrajectoryDelete_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__DragTrajectoryDelete_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__DragTrajectoryDelete_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DragTrajectoryDelete_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryDelete_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DragTrajectoryDelete_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/DragTrajectoryDelete_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryDelete_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryDelete_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Response__init(msg: *mut DragTrajectoryDelete_Response) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Response>);
    fn tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryDelete_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryDelete_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryDelete_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for DragTrajectoryDelete_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__DragTrajectoryDelete_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__DragTrajectoryDelete_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DragTrajectoryDelete_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryDelete_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DragTrajectoryDelete_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/DragTrajectoryDelete_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryDelete_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryList_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__DragTrajectoryList_Request__init(msg: *mut DragTrajectoryList_Request) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryList_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryList_Request>);
    fn tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DragTrajectoryList_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryList_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryList_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryList_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for DragTrajectoryList_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__DragTrajectoryList_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__DragTrajectoryList_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DragTrajectoryList_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryList_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DragTrajectoryList_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/DragTrajectoryList_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryList_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryList_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__DragTrajectoryList_Response__init(msg: *mut DragTrajectoryList_Response) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryList_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryList_Response>);
    fn tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<DragTrajectoryList_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<DragTrajectoryList_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryList_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryList_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 轨迹文件名列表；查询成功但控制器无轨迹时为空数组
    pub trajectory_files: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

}



impl Default for DragTrajectoryList_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__DragTrajectoryList_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__DragTrajectoryList_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for DragTrajectoryList_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryList_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for DragTrajectoryList_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/DragTrajectoryList_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__DragTrajectoryList_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetToolParam_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetToolParam_Request__init(msg: *mut SetToolParam_Request) -> bool;
    fn tl_ros2_interface__srv__SetToolParam_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetToolParam_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetToolParam_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetToolParam_Request>);
    fn tl_ros2_interface__srv__SetToolParam_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetToolParam_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetToolParam_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetToolParam_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetToolParam_Request {
    /// 工具手编号
    pub tool_num: i32,

    /// 工具参数（位置 m、旋转 rad、质量 kg，见 ToolParam.msg）
    pub param: super::super::msg::rmw::ToolParam,

}



impl Default for SetToolParam_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetToolParam_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetToolParam_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetToolParam_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetToolParam_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetToolParam_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetToolParam_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetToolParam_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetToolParam_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetToolParam_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetToolParam_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetToolParam_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetToolParam_Response__init(msg: *mut SetToolParam_Response) -> bool;
    fn tl_ros2_interface__srv__SetToolParam_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetToolParam_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetToolParam_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetToolParam_Response>);
    fn tl_ros2_interface__srv__SetToolParam_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetToolParam_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetToolParam_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetToolParam_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetToolParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetToolParam_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetToolParam_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetToolParam_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetToolParam_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetToolParam_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetToolParam_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetToolParam_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetToolParam_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetToolParam_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetToolParam_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetToolParam_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetUserCoord_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetUserCoord_Request__init(msg: *mut SetUserCoord_Request) -> bool;
    fn tl_ros2_interface__srv__SetUserCoord_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetUserCoord_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetUserCoord_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetUserCoord_Request>);
    fn tl_ros2_interface__srv__SetUserCoord_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetUserCoord_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetUserCoord_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetUserCoord_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetUserCoord_Request {
    /// 用户坐标系编号（1~N）
    pub user_num: i32,

    /// 用户坐标（position m + rpy rad）
    pub pos: super::super::msg::rmw::CartesianPose,

}



impl Default for SetUserCoord_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetUserCoord_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetUserCoord_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetUserCoord_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetUserCoord_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetUserCoord_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetUserCoord_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetUserCoord_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetUserCoord_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetUserCoord_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetUserCoord_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetUserCoord_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetUserCoord_Response__init(msg: *mut SetUserCoord_Response) -> bool;
    fn tl_ros2_interface__srv__SetUserCoord_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetUserCoord_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetUserCoord_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetUserCoord_Response>);
    fn tl_ros2_interface__srv__SetUserCoord_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetUserCoord_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetUserCoord_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetUserCoord_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetUserCoord_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetUserCoord_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetUserCoord_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetUserCoord_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetUserCoord_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetUserCoord_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetUserCoord_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetUserCoord_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetUserCoord_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetUserCoord_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetUserCoord_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetUserCoord_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentCoord_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetCurrentCoord_Request__init(msg: *mut SetCurrentCoord_Request) -> bool;
    fn tl_ros2_interface__srv__SetCurrentCoord_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentCoord_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetCurrentCoord_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentCoord_Request>);
    fn tl_ros2_interface__srv__SetCurrentCoord_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetCurrentCoord_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetCurrentCoord_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetCurrentCoord_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentCoord_Request {
    /// 坐标系：0=关节 1=基坐标 2=工具 3=用户
    pub coord: i32,

}



impl Default for SetCurrentCoord_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetCurrentCoord_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetCurrentCoord_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetCurrentCoord_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentCoord_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentCoord_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentCoord_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetCurrentCoord_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetCurrentCoord_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetCurrentCoord_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentCoord_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentCoord_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetCurrentCoord_Response__init(msg: *mut SetCurrentCoord_Response) -> bool;
    fn tl_ros2_interface__srv__SetCurrentCoord_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentCoord_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetCurrentCoord_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentCoord_Response>);
    fn tl_ros2_interface__srv__SetCurrentCoord_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetCurrentCoord_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetCurrentCoord_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetCurrentCoord_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentCoord_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetCurrentCoord_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetCurrentCoord_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetCurrentCoord_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetCurrentCoord_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentCoord_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentCoord_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentCoord_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetCurrentCoord_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetCurrentCoord_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetCurrentCoord_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentCoord_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentCoord_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentCoord_Request__init(msg: *mut GetCurrentCoord_Request) -> bool;
    fn tl_ros2_interface__srv__GetCurrentCoord_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentCoord_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentCoord_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentCoord_Request>);
    fn tl_ros2_interface__srv__GetCurrentCoord_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentCoord_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentCoord_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentCoord_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentCoord_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentCoord_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentCoord_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentCoord_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentCoord_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentCoord_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentCoord_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentCoord_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentCoord_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentCoord_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentCoord_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentCoord_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentCoord_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentCoord_Response__init(msg: *mut GetCurrentCoord_Response) -> bool;
    fn tl_ros2_interface__srv__GetCurrentCoord_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentCoord_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentCoord_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentCoord_Response>);
    fn tl_ros2_interface__srv__GetCurrentCoord_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentCoord_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentCoord_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentCoord_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentCoord_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 当前坐标系：0=关节 1=基坐标 2=工具 3=用户
    pub coord: i32,

}



impl Default for GetCurrentCoord_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentCoord_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentCoord_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentCoord_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentCoord_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentCoord_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentCoord_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentCoord_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentCoord_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentCoord_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentCoord_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCoordNum_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetCoordNum_Request__init(msg: *mut SetCoordNum_Request) -> bool;
    fn tl_ros2_interface__srv__SetCoordNum_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetCoordNum_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetCoordNum_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetCoordNum_Request>);
    fn tl_ros2_interface__srv__SetCoordNum_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetCoordNum_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetCoordNum_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetCoordNum_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCoordNum_Request {
    /// 工具坐标系编号
    pub tool_num: i32,

    /// 用户坐标系编号
    pub user_num: i32,

}



impl Default for SetCoordNum_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetCoordNum_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetCoordNum_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetCoordNum_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCoordNum_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCoordNum_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCoordNum_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetCoordNum_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetCoordNum_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetCoordNum_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCoordNum_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCoordNum_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetCoordNum_Response__init(msg: *mut SetCoordNum_Response) -> bool;
    fn tl_ros2_interface__srv__SetCoordNum_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetCoordNum_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetCoordNum_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetCoordNum_Response>);
    fn tl_ros2_interface__srv__SetCoordNum_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetCoordNum_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetCoordNum_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetCoordNum_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCoordNum_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetCoordNum_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetCoordNum_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetCoordNum_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetCoordNum_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCoordNum_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCoordNum_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCoordNum_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetCoordNum_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetCoordNum_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetCoordNum_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCoordNum_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCoordNum_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCoordNum_Request__init(msg: *mut GetCoordNum_Request) -> bool;
    fn tl_ros2_interface__srv__GetCoordNum_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCoordNum_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCoordNum_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCoordNum_Request>);
    fn tl_ros2_interface__srv__GetCoordNum_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCoordNum_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCoordNum_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCoordNum_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCoordNum_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCoordNum_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCoordNum_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCoordNum_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCoordNum_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCoordNum_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCoordNum_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCoordNum_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCoordNum_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCoordNum_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCoordNum_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCoordNum_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCoordNum_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCoordNum_Response__init(msg: *mut GetCoordNum_Response) -> bool;
    fn tl_ros2_interface__srv__GetCoordNum_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCoordNum_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCoordNum_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCoordNum_Response>);
    fn tl_ros2_interface__srv__GetCoordNum_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCoordNum_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCoordNum_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCoordNum_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCoordNum_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 当前工具坐标系编号
    pub tool_num: i32,

    /// 当前用户坐标系编号
    pub user_num: i32,

}



impl Default for GetCoordNum_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCoordNum_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCoordNum_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCoordNum_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCoordNum_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCoordNum_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCoordNum_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCoordNum_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCoordNum_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCoordNum_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCoordNum_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDigitalOutput_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetDigitalOutput_Request__init(msg: *mut SetDigitalOutput_Request) -> bool;
    fn tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetDigitalOutput_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetDigitalOutput_Request>);
    fn tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetDigitalOutput_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetDigitalOutput_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetDigitalOutput_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDigitalOutput_Request {
    /// 输出端口号
    pub port: i32,

    /// 输出值：0=低，1=高
    pub value: i32,

}



impl Default for SetDigitalOutput_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetDigitalOutput_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetDigitalOutput_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetDigitalOutput_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetDigitalOutput_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetDigitalOutput_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetDigitalOutput_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDigitalOutput_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDigitalOutput_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetDigitalOutput_Response__init(msg: *mut SetDigitalOutput_Response) -> bool;
    fn tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetDigitalOutput_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetDigitalOutput_Response>);
    fn tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetDigitalOutput_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetDigitalOutput_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetDigitalOutput_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDigitalOutput_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetDigitalOutput_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetDigitalOutput_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetDigitalOutput_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetDigitalOutput_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetDigitalOutput_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetDigitalOutput_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetDigitalOutput_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDigitalOutput_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDigitalInputOutput_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Request__init(msg: *mut GetDigitalInputOutput_Request) -> bool;
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Request>);
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetDigitalInputOutput_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDigitalInputOutput_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetDigitalInputOutput_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetDigitalInputOutput_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetDigitalInputOutput_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetDigitalInputOutput_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetDigitalInputOutput_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetDigitalInputOutput_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetDigitalInputOutput_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDigitalInputOutput_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDigitalInputOutput_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Response__init(msg: *mut GetDigitalInputOutput_Response) -> bool;
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Response>);
    fn tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetDigitalInputOutput_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetDigitalInputOutput_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDigitalInputOutput_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 数字输入状态（0=低，1=高）
    pub input: rosidl_runtime_rs::Sequence<i32>,

    /// 数字输出状态（0=低，1=高）
    pub output: rosidl_runtime_rs::Sequence<i32>,

}



impl Default for GetDigitalInputOutput_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetDigitalInputOutput_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetDigitalInputOutput_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetDigitalInputOutput_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetDigitalInputOutput_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetDigitalInputOutput_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetDigitalInputOutput_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDigitalInputOutput_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusWrite_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__ModbusWrite_Request__init(msg: *mut ModbusWrite_Request) -> bool;
    fn tl_ros2_interface__srv__ModbusWrite_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusWrite_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__ModbusWrite_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusWrite_Request>);
    fn tl_ros2_interface__srv__ModbusWrite_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusWrite_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusWrite_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__ModbusWrite_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusWrite_Request {
    /// 主站编号
    pub master_id: i32,

    /// 寄存器起始地址
    pub addr: i32,

    /// 要写入的寄存器值
    pub data: rosidl_runtime_rs::Sequence<i32>,

    /// 主站参数
    pub master_param: super::super::msg::rmw::ModbusMasterParam,

}



impl Default for ModbusWrite_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__ModbusWrite_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__ModbusWrite_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusWrite_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusWrite_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusWrite_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusWrite_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusWrite_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusWrite_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/ModbusWrite_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusWrite_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusWrite_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__ModbusWrite_Response__init(msg: *mut ModbusWrite_Response) -> bool;
    fn tl_ros2_interface__srv__ModbusWrite_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusWrite_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__ModbusWrite_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusWrite_Response>);
    fn tl_ros2_interface__srv__ModbusWrite_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusWrite_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusWrite_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__ModbusWrite_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusWrite_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for ModbusWrite_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__ModbusWrite_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__ModbusWrite_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusWrite_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusWrite_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusWrite_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusWrite_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusWrite_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusWrite_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/ModbusWrite_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusWrite_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusRead_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__ModbusRead_Request__init(msg: *mut ModbusRead_Request) -> bool;
    fn tl_ros2_interface__srv__ModbusRead_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusRead_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__ModbusRead_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusRead_Request>);
    fn tl_ros2_interface__srv__ModbusRead_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusRead_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusRead_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__ModbusRead_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusRead_Request {
    /// 主站编号
    pub master_id: i32,

    /// 寄存器起始地址
    pub addr: i32,

    /// 读取寄存器数量
    pub quantity: i32,

    /// 主站参数
    pub master_param: super::super::msg::rmw::ModbusMasterParam,

}



impl Default for ModbusRead_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__ModbusRead_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__ModbusRead_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusRead_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusRead_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusRead_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusRead_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusRead_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusRead_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/ModbusRead_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusRead_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusRead_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__ModbusRead_Response__init(msg: *mut ModbusRead_Response) -> bool;
    fn tl_ros2_interface__srv__ModbusRead_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ModbusRead_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__ModbusRead_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ModbusRead_Response>);
    fn tl_ros2_interface__srv__ModbusRead_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ModbusRead_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ModbusRead_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__ModbusRead_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusRead_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 读到的寄存器值
    pub data: rosidl_runtime_rs::Sequence<i32>,

}



impl Default for ModbusRead_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__ModbusRead_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__ModbusRead_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ModbusRead_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusRead_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusRead_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ModbusRead_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ModbusRead_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ModbusRead_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/ModbusRead_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ModbusRead_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__CoordTransform_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__CoordTransform_Request__init(msg: *mut CoordTransform_Request) -> bool;
    fn tl_ros2_interface__srv__CoordTransform_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CoordTransform_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__CoordTransform_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CoordTransform_Request>);
    fn tl_ros2_interface__srv__CoordTransform_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CoordTransform_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<CoordTransform_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__CoordTransform_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CoordTransform_Request {
    /// 源坐标系：0=关节 1=基坐标 2=工具 3=用户
    pub origin_coord: i32,

    /// 目标坐标系：0=关节 1=基坐标 2=工具 3=用户
    pub target_coord: i32,

    /// 形态
    pub form: i32,

    /// 源坐标（关节：rad；直角/工具/用户：m + rad）
    pub origin_pos: rosidl_runtime_rs::Sequence<f64>,

    /// 逆解参考关节角（rad）
    pub reference_pos: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for CoordTransform_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__CoordTransform_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__CoordTransform_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CoordTransform_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__CoordTransform_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__CoordTransform_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__CoordTransform_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CoordTransform_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CoordTransform_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/CoordTransform_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__CoordTransform_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__CoordTransform_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__CoordTransform_Response__init(msg: *mut CoordTransform_Response) -> bool;
    fn tl_ros2_interface__srv__CoordTransform_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<CoordTransform_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__CoordTransform_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<CoordTransform_Response>);
    fn tl_ros2_interface__srv__CoordTransform_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<CoordTransform_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<CoordTransform_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__CoordTransform_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CoordTransform_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 转换结果（关节：rad；直角/工具/用户：m + rad）
    pub target_pos: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for CoordTransform_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__CoordTransform_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__CoordTransform_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for CoordTransform_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__CoordTransform_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__CoordTransform_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__CoordTransform_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for CoordTransform_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for CoordTransform_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/CoordTransform_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__CoordTransform_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosReachable_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetPosReachable_Request__init(msg: *mut GetPosReachable_Request) -> bool;
    fn tl_ros2_interface__srv__GetPosReachable_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetPosReachable_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetPosReachable_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetPosReachable_Request>);
    fn tl_ros2_interface__srv__GetPosReachable_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetPosReachable_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetPosReachable_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetPosReachable_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosReachable_Request {
    /// 长度 14，布局同全局点位：[0]坐标系 [1]单位制 [2]形态 [3]工具 [4]用户 [5][6]备用 [7-13]点位（位置 mm、角度按 [1]）
    pub pos: rosidl_runtime_rs::Sequence<f64>,

    /// 运动类型："MOVJ" 或 "MOVL"
    pub move_type: rosidl_runtime_rs::String,

}



impl Default for GetPosReachable_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetPosReachable_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetPosReachable_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetPosReachable_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosReachable_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosReachable_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosReachable_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetPosReachable_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetPosReachable_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetPosReachable_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosReachable_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosReachable_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetPosReachable_Response__init(msg: *mut GetPosReachable_Response) -> bool;
    fn tl_ros2_interface__srv__GetPosReachable_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetPosReachable_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetPosReachable_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetPosReachable_Response>);
    fn tl_ros2_interface__srv__GetPosReachable_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetPosReachable_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetPosReachable_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetPosReachable_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosReachable_Response {
    /// 查询本身是否成功（与可达性解耦）
    pub success: bool,

    /// 成功/失败描述
    pub message: rosidl_runtime_rs::String,

    /// success=true 时有效：true=可达，false=不可达
    pub reachable: bool,

}



impl Default for GetPosReachable_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetPosReachable_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetPosReachable_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetPosReachable_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosReachable_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosReachable_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosReachable_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetPosReachable_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetPosReachable_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetPosReachable_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosReachable_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDHParam_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetDHParam_Request__init(msg: *mut GetDHParam_Request) -> bool;
    fn tl_ros2_interface__srv__GetDHParam_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetDHParam_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetDHParam_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetDHParam_Request>);
    fn tl_ros2_interface__srv__GetDHParam_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetDHParam_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetDHParam_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetDHParam_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDHParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetDHParam_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetDHParam_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetDHParam_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetDHParam_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDHParam_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDHParam_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDHParam_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetDHParam_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetDHParam_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetDHParam_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDHParam_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDHParam_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetDHParam_Response__init(msg: *mut GetDHParam_Response) -> bool;
    fn tl_ros2_interface__srv__GetDHParam_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetDHParam_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetDHParam_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetDHParam_Response>);
    fn tl_ros2_interface__srv__GetDHParam_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetDHParam_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetDHParam_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetDHParam_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDHParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// DH 参数（单位见 RobotDHParam.msg）
    pub param: super::super::msg::rmw::RobotDHParam,

}



impl Default for GetDHParam_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetDHParam_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetDHParam_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetDHParam_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDHParam_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDHParam_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetDHParam_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetDHParam_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetDHParam_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetDHParam_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetDHParam_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoJ_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__OpenServoJ_Request__init(msg: *mut OpenServoJ_Request) -> bool;
    fn tl_ros2_interface__srv__OpenServoJ_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<OpenServoJ_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__OpenServoJ_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<OpenServoJ_Request>);
    fn tl_ros2_interface__srv__OpenServoJ_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<OpenServoJ_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<OpenServoJ_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__OpenServoJ_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoJ_Request {
    /// 各轴最大速度，固定 7 元素，单位：rad/s
    pub vmax: rosidl_runtime_rs::Sequence<f64>,

    /// 各轴最大加速度，固定 7 元素，单位：rad/s²
    pub amax: rosidl_runtime_rs::Sequence<f64>,

    /// 各轴最大加加速度，固定 7 元素，单位：rad/s³
    pub jmax: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for OpenServoJ_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__OpenServoJ_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__OpenServoJ_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for OpenServoJ_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoJ_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoJ_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoJ_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for OpenServoJ_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for OpenServoJ_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/OpenServoJ_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoJ_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoJ_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__OpenServoJ_Response__init(msg: *mut OpenServoJ_Response) -> bool;
    fn tl_ros2_interface__srv__OpenServoJ_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<OpenServoJ_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__OpenServoJ_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<OpenServoJ_Response>);
    fn tl_ros2_interface__srv__OpenServoJ_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<OpenServoJ_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<OpenServoJ_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__OpenServoJ_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoJ_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for OpenServoJ_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__OpenServoJ_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__OpenServoJ_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for OpenServoJ_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoJ_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoJ_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoJ_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for OpenServoJ_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for OpenServoJ_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/OpenServoJ_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoJ_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoCst_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__OpenServoCst_Request__init(msg: *mut OpenServoCst_Request) -> bool;
    fn tl_ros2_interface__srv__OpenServoCst_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<OpenServoCst_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__OpenServoCst_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<OpenServoCst_Request>);
    fn tl_ros2_interface__srv__OpenServoCst_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<OpenServoCst_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<OpenServoCst_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__OpenServoCst_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoCst_Request {
    /// false（默认值）= 开启重力补偿；true = 关闭
    pub disable_gravity_compensation: bool,

}



impl Default for OpenServoCst_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__OpenServoCst_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__OpenServoCst_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for OpenServoCst_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoCst_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoCst_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoCst_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for OpenServoCst_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for OpenServoCst_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/OpenServoCst_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoCst_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoCst_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__OpenServoCst_Response__init(msg: *mut OpenServoCst_Response) -> bool;
    fn tl_ros2_interface__srv__OpenServoCst_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<OpenServoCst_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__OpenServoCst_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<OpenServoCst_Response>);
    fn tl_ros2_interface__srv__OpenServoCst_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<OpenServoCst_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<OpenServoCst_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__OpenServoCst_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoCst_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for OpenServoCst_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__OpenServoCst_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__OpenServoCst_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for OpenServoCst_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoCst_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoCst_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__OpenServoCst_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for OpenServoCst_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for OpenServoCst_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/OpenServoCst_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__OpenServoCst_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentMode_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetCurrentMode_Request__init(msg: *mut SetCurrentMode_Request) -> bool;
    fn tl_ros2_interface__srv__SetCurrentMode_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentMode_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetCurrentMode_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentMode_Request>);
    fn tl_ros2_interface__srv__SetCurrentMode_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetCurrentMode_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetCurrentMode_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetCurrentMode_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentMode_Request {
    /// 模式：0=示教 1=远程 2=运行
    pub mode: i32,

}



impl Default for SetCurrentMode_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetCurrentMode_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetCurrentMode_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetCurrentMode_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentMode_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentMode_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentMode_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetCurrentMode_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetCurrentMode_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetCurrentMode_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentMode_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentMode_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetCurrentMode_Response__init(msg: *mut SetCurrentMode_Response) -> bool;
    fn tl_ros2_interface__srv__SetCurrentMode_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentMode_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetCurrentMode_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetCurrentMode_Response>);
    fn tl_ros2_interface__srv__SetCurrentMode_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetCurrentMode_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetCurrentMode_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetCurrentMode_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentMode_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetCurrentMode_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetCurrentMode_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetCurrentMode_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetCurrentMode_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentMode_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentMode_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetCurrentMode_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetCurrentMode_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetCurrentMode_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetCurrentMode_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetCurrentMode_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMode_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentMode_Request__init(msg: *mut GetCurrentMode_Request) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMode_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMode_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMode_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMode_Request>);
    fn tl_ros2_interface__srv__GetCurrentMode_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentMode_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMode_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentMode_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMode_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentMode_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentMode_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentMode_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentMode_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMode_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMode_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMode_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMode_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentMode_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentMode_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMode_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMode_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentMode_Response__init(msg: *mut GetCurrentMode_Response) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMode_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMode_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMode_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMode_Response>);
    fn tl_ros2_interface__srv__GetCurrentMode_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentMode_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMode_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentMode_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMode_Response {
    /// 当前模式：0=示教 1=远程 2=运行
    pub mode: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for GetCurrentMode_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentMode_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentMode_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentMode_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMode_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMode_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMode_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMode_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentMode_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentMode_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMode_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionSetStatus_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Request__init(msg: *mut QueueMotionSetStatus_Request) -> bool;
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Request>);
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__QueueMotionSetStatus_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionSetStatus_Request {
    /// true=打开队列模式，false=关闭
    pub status: bool,

}



impl Default for QueueMotionSetStatus_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__QueueMotionSetStatus_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__QueueMotionSetStatus_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for QueueMotionSetStatus_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionSetStatus_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionSetStatus_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionSetStatus_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for QueueMotionSetStatus_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for QueueMotionSetStatus_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/QueueMotionSetStatus_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionSetStatus_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionSetStatus_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Response__init(msg: *mut QueueMotionSetStatus_Response) -> bool;
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Response>);
    fn tl_ros2_interface__srv__QueueMotionSetStatus_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<QueueMotionSetStatus_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__QueueMotionSetStatus_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionSetStatus_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for QueueMotionSetStatus_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__QueueMotionSetStatus_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__QueueMotionSetStatus_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for QueueMotionSetStatus_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionSetStatus_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionSetStatus_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionSetStatus_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for QueueMotionSetStatus_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for QueueMotionSetStatus_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/QueueMotionSetStatus_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionSetStatus_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionMoveJ_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Request__init(msg: *mut QueueMotionMoveJ_Request) -> bool;
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Request>);
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__QueueMotionMoveJ_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionMoveJ_Request {
    /// false=新队列立即执行；true=继续排队不运动
    pub is_continue: bool,

    /// 运动指令（单位与布局见 MoveCommand.msg，velocity 同 MOVJ 口径 %）
    pub cmd: super::super::msg::rmw::MoveCommand,

}



impl Default for QueueMotionMoveJ_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__QueueMotionMoveJ_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__QueueMotionMoveJ_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for QueueMotionMoveJ_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for QueueMotionMoveJ_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for QueueMotionMoveJ_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/QueueMotionMoveJ_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionMoveJ_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionMoveJ_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Response__init(msg: *mut QueueMotionMoveJ_Response) -> bool;
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Response>);
    fn tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<QueueMotionMoveJ_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__QueueMotionMoveJ_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionMoveJ_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for QueueMotionMoveJ_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__QueueMotionMoveJ_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__QueueMotionMoveJ_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for QueueMotionMoveJ_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for QueueMotionMoveJ_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for QueueMotionMoveJ_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/QueueMotionMoveJ_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__QueueMotionMoveJ_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotJointParam_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetRobotJointParam_Request__init(msg: *mut GetRobotJointParam_Request) -> bool;
    fn tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetRobotJointParam_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetRobotJointParam_Request>);
    fn tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetRobotJointParam_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetRobotJointParam_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetRobotJointParam_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotJointParam_Request {
    /// 关节轴序号（从 1 开始）
    pub id: i32,

}



impl Default for GetRobotJointParam_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetRobotJointParam_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetRobotJointParam_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetRobotJointParam_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetRobotJointParam_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetRobotJointParam_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetRobotJointParam_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotJointParam_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotJointParam_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetRobotJointParam_Response__init(msg: *mut GetRobotJointParam_Response) -> bool;
    fn tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetRobotJointParam_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetRobotJointParam_Response>);
    fn tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetRobotJointParam_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetRobotJointParam_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetRobotJointParam_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotJointParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 关节参数（单位见 RobotJointParam.msg）
    pub param: super::super::msg::rmw::RobotJointParam,

}



impl Default for GetRobotJointParam_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetRobotJointParam_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetRobotJointParam_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetRobotJointParam_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetRobotJointParam_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetRobotJointParam_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetRobotJointParam_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotJointParam_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetControllerIP_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetControllerIP_Request__init(msg: *mut SetControllerIP_Request) -> bool;
    fn tl_ros2_interface__srv__SetControllerIP_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetControllerIP_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetControllerIP_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetControllerIP_Request>);
    fn tl_ros2_interface__srv__SetControllerIP_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetControllerIP_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetControllerIP_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetControllerIP_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetControllerIP_Request {
    /// 网口名称（如 "eth0"）
    pub name: rosidl_runtime_rs::String,

    /// IP 地址
    pub addr: rosidl_runtime_rs::String,

    /// 网关地址
    pub gateway: rosidl_runtime_rs::String,

    /// DNS 地址
    pub dns: rosidl_runtime_rs::String,

}



impl Default for SetControllerIP_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetControllerIP_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetControllerIP_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetControllerIP_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetControllerIP_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetControllerIP_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetControllerIP_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetControllerIP_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetControllerIP_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetControllerIP_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetControllerIP_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetControllerIP_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetControllerIP_Response__init(msg: *mut SetControllerIP_Response) -> bool;
    fn tl_ros2_interface__srv__SetControllerIP_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetControllerIP_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetControllerIP_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetControllerIP_Response>);
    fn tl_ros2_interface__srv__SetControllerIP_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetControllerIP_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetControllerIP_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetControllerIP_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetControllerIP_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetControllerIP_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetControllerIP_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetControllerIP_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetControllerIP_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetControllerIP_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetControllerIP_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetControllerIP_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetControllerIP_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetControllerIP_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetControllerIP_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetControllerIP_Response() }
  }
}






#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetSpeed() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetSpeed
#[allow(missing_docs, non_camel_case_types)]
pub struct SetSpeed;

impl rosidl_runtime_rs::Service for SetSpeed {
    type Request = SetSpeed_Request;
    type Response = SetSpeed_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetSpeed() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetSpeed() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetSpeed
#[allow(missing_docs, non_camel_case_types)]
pub struct GetSpeed;

impl rosidl_runtime_rs::Service for GetSpeed {
    type Request = GetSpeed_Request;
    type Response = GetSpeed_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetSpeed() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetArmStatus() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetArmStatus
#[allow(missing_docs, non_camel_case_types)]
pub struct GetArmStatus;

impl rosidl_runtime_rs::Service for GetArmStatus {
    type Request = GetArmStatus_Request;
    type Response = GetArmStatus_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetArmStatus() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__Fk() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__Fk
#[allow(missing_docs, non_camel_case_types)]
pub struct Fk;

impl rosidl_runtime_rs::Service for Fk {
    type Request = Fk_Request;
    type Response = Fk_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__Fk() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__Ik() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__Ik
#[allow(missing_docs, non_camel_case_types)]
pub struct Ik;

impl rosidl_runtime_rs::Service for Ik {
    type Request = Ik_Request;
    type Response = Ik_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__Ik() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__Jogging() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__Jogging
#[allow(missing_docs, non_camel_case_types)]
pub struct Jogging;

impl rosidl_runtime_rs::Service for Jogging {
    type Request = Jogging_Request;
    type Response = Jogging_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__Jogging() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetDragMode() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetDragMode
#[allow(missing_docs, non_camel_case_types)]
pub struct SetDragMode;

impl rosidl_runtime_rs::Service for SetDragMode {
    type Request = SetDragMode_Request;
    type Response = SetDragMode_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetDragMode() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetTeachType() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetTeachType
#[allow(missing_docs, non_camel_case_types)]
pub struct SetTeachType;

impl rosidl_runtime_rs::Service for SetTeachType {
    type Request = SetTeachType_Request;
    type Response = SetTeachType_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetTeachType() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetTeachType() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetTeachType
#[allow(missing_docs, non_camel_case_types)]
pub struct GetTeachType;

impl rosidl_runtime_rs::Service for GetTeachType {
    type Request = GetTeachType_Request;
    type Response = GetTeachType_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetTeachType() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__TrackSave() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__TrackSave
#[allow(missing_docs, non_camel_case_types)]
pub struct TrackSave;

impl rosidl_runtime_rs::Service for TrackSave {
    type Request = TrackSave_Request;
    type Response = TrackSave_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__TrackSave() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__DragTrajectoryPlayback() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryPlayback
#[allow(missing_docs, non_camel_case_types)]
pub struct DragTrajectoryPlayback;

impl rosidl_runtime_rs::Service for DragTrajectoryPlayback {
    type Request = DragTrajectoryPlayback_Request;
    type Response = DragTrajectoryPlayback_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__DragTrajectoryPlayback() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__DragTrajectoryDelete() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryDelete
#[allow(missing_docs, non_camel_case_types)]
pub struct DragTrajectoryDelete;

impl rosidl_runtime_rs::Service for DragTrajectoryDelete {
    type Request = DragTrajectoryDelete_Request;
    type Response = DragTrajectoryDelete_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__DragTrajectoryDelete() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__DragTrajectoryList() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__DragTrajectoryList
#[allow(missing_docs, non_camel_case_types)]
pub struct DragTrajectoryList;

impl rosidl_runtime_rs::Service for DragTrajectoryList {
    type Request = DragTrajectoryList_Request;
    type Response = DragTrajectoryList_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__DragTrajectoryList() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetToolParam() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetToolParam
#[allow(missing_docs, non_camel_case_types)]
pub struct SetToolParam;

impl rosidl_runtime_rs::Service for SetToolParam {
    type Request = SetToolParam_Request;
    type Response = SetToolParam_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetToolParam() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetUserCoord() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetUserCoord
#[allow(missing_docs, non_camel_case_types)]
pub struct SetUserCoord;

impl rosidl_runtime_rs::Service for SetUserCoord {
    type Request = SetUserCoord_Request;
    type Response = SetUserCoord_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetUserCoord() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetCurrentCoord() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetCurrentCoord
#[allow(missing_docs, non_camel_case_types)]
pub struct SetCurrentCoord;

impl rosidl_runtime_rs::Service for SetCurrentCoord {
    type Request = SetCurrentCoord_Request;
    type Response = SetCurrentCoord_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetCurrentCoord() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentCoord() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentCoord
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCurrentCoord;

impl rosidl_runtime_rs::Service for GetCurrentCoord {
    type Request = GetCurrentCoord_Request;
    type Response = GetCurrentCoord_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentCoord() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetCoordNum() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetCoordNum
#[allow(missing_docs, non_camel_case_types)]
pub struct SetCoordNum;

impl rosidl_runtime_rs::Service for SetCoordNum {
    type Request = SetCoordNum_Request;
    type Response = SetCoordNum_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetCoordNum() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCoordNum() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetCoordNum
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCoordNum;

impl rosidl_runtime_rs::Service for GetCoordNum {
    type Request = GetCoordNum_Request;
    type Response = GetCoordNum_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCoordNum() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetDigitalOutput() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetDigitalOutput
#[allow(missing_docs, non_camel_case_types)]
pub struct SetDigitalOutput;

impl rosidl_runtime_rs::Service for SetDigitalOutput {
    type Request = SetDigitalOutput_Request;
    type Response = SetDigitalOutput_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetDigitalOutput() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetDigitalInputOutput() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetDigitalInputOutput
#[allow(missing_docs, non_camel_case_types)]
pub struct GetDigitalInputOutput;

impl rosidl_runtime_rs::Service for GetDigitalInputOutput {
    type Request = GetDigitalInputOutput_Request;
    type Response = GetDigitalInputOutput_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetDigitalInputOutput() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__ModbusWrite() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__ModbusWrite
#[allow(missing_docs, non_camel_case_types)]
pub struct ModbusWrite;

impl rosidl_runtime_rs::Service for ModbusWrite {
    type Request = ModbusWrite_Request;
    type Response = ModbusWrite_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__ModbusWrite() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__ModbusRead() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__ModbusRead
#[allow(missing_docs, non_camel_case_types)]
pub struct ModbusRead;

impl rosidl_runtime_rs::Service for ModbusRead {
    type Request = ModbusRead_Request;
    type Response = ModbusRead_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__ModbusRead() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__CoordTransform() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__CoordTransform
#[allow(missing_docs, non_camel_case_types)]
pub struct CoordTransform;

impl rosidl_runtime_rs::Service for CoordTransform {
    type Request = CoordTransform_Request;
    type Response = CoordTransform_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__CoordTransform() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetPosReachable() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetPosReachable
#[allow(missing_docs, non_camel_case_types)]
pub struct GetPosReachable;

impl rosidl_runtime_rs::Service for GetPosReachable {
    type Request = GetPosReachable_Request;
    type Response = GetPosReachable_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetPosReachable() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetDHParam() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetDHParam
#[allow(missing_docs, non_camel_case_types)]
pub struct GetDHParam;

impl rosidl_runtime_rs::Service for GetDHParam {
    type Request = GetDHParam_Request;
    type Response = GetDHParam_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetDHParam() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__OpenServoJ() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__OpenServoJ
#[allow(missing_docs, non_camel_case_types)]
pub struct OpenServoJ;

impl rosidl_runtime_rs::Service for OpenServoJ {
    type Request = OpenServoJ_Request;
    type Response = OpenServoJ_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__OpenServoJ() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__OpenServoCst() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__OpenServoCst
#[allow(missing_docs, non_camel_case_types)]
pub struct OpenServoCst;

impl rosidl_runtime_rs::Service for OpenServoCst {
    type Request = OpenServoCst_Request;
    type Response = OpenServoCst_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__OpenServoCst() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetCurrentMode() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetCurrentMode
#[allow(missing_docs, non_camel_case_types)]
pub struct SetCurrentMode;

impl rosidl_runtime_rs::Service for SetCurrentMode {
    type Request = SetCurrentMode_Request;
    type Response = SetCurrentMode_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetCurrentMode() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentMode() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentMode
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCurrentMode;

impl rosidl_runtime_rs::Service for GetCurrentMode {
    type Request = GetCurrentMode_Request;
    type Response = GetCurrentMode_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentMode() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__QueueMotionSetStatus() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__QueueMotionSetStatus
#[allow(missing_docs, non_camel_case_types)]
pub struct QueueMotionSetStatus;

impl rosidl_runtime_rs::Service for QueueMotionSetStatus {
    type Request = QueueMotionSetStatus_Request;
    type Response = QueueMotionSetStatus_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__QueueMotionSetStatus() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__QueueMotionMoveJ() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__QueueMotionMoveJ
#[allow(missing_docs, non_camel_case_types)]
pub struct QueueMotionMoveJ;

impl rosidl_runtime_rs::Service for QueueMotionMoveJ {
    type Request = QueueMotionMoveJ_Request;
    type Response = QueueMotionMoveJ_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__QueueMotionMoveJ() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetRobotJointParam() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetRobotJointParam
#[allow(missing_docs, non_camel_case_types)]
pub struct GetRobotJointParam;

impl rosidl_runtime_rs::Service for GetRobotJointParam {
    type Request = GetRobotJointParam_Request;
    type Response = GetRobotJointParam_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetRobotJointParam() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetControllerIP() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetControllerIP
#[allow(missing_docs, non_camel_case_types)]
pub struct SetControllerIP;

impl rosidl_runtime_rs::Service for SetControllerIP {
    type Request = SetControllerIP_Request;
    type Response = SetControllerIP_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetControllerIP() }
    }
}


