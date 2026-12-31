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
    /// 单位: %（范围 0~100，tl_driver 侧校验）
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

    /// 单位: %（0~100）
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub axis: i32,


    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackPlayback_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__TrackPlayback_Request__init(msg: *mut TrackPlayback_Request) -> bool;
    fn tl_ros2_interface__srv__TrackPlayback_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TrackPlayback_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__TrackPlayback_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TrackPlayback_Request>);
    fn tl_ros2_interface__srv__TrackPlayback_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TrackPlayback_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<TrackPlayback_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__TrackPlayback_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackPlayback_Request {
    /// 回放速度（SDK 头 track_record_playback 仅写「速度」，未标注单位）
    pub vel: i32,

}



impl Default for TrackPlayback_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__TrackPlayback_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__TrackPlayback_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TrackPlayback_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackPlayback_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackPlayback_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackPlayback_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TrackPlayback_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TrackPlayback_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/TrackPlayback_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackPlayback_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackPlayback_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__TrackPlayback_Response__init(msg: *mut TrackPlayback_Response) -> bool;
    fn tl_ros2_interface__srv__TrackPlayback_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<TrackPlayback_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__TrackPlayback_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<TrackPlayback_Response>);
    fn tl_ros2_interface__srv__TrackPlayback_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<TrackPlayback_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<TrackPlayback_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__TrackPlayback_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackPlayback_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for TrackPlayback_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__TrackPlayback_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__TrackPlayback_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for TrackPlayback_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackPlayback_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackPlayback_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__TrackPlayback_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for TrackPlayback_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for TrackPlayback_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/TrackPlayback_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__TrackPlayback_Response() }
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub tool_num: i32,

    /// 单位见 ToolParam.msg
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub user_num: i32,

    /// pos.position 单位: mm，pos.rpy 单位: rad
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetAxisZeroPos_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetAxisZeroPos_Request__init(msg: *mut SetAxisZeroPos_Request) -> bool;
    fn tl_ros2_interface__srv__SetAxisZeroPos_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetAxisZeroPos_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetAxisZeroPos_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetAxisZeroPos_Request>);
    fn tl_ros2_interface__srv__SetAxisZeroPos_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetAxisZeroPos_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetAxisZeroPos_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetAxisZeroPos_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAxisZeroPos_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub axis: i32,

}



impl Default for SetAxisZeroPos_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetAxisZeroPos_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetAxisZeroPos_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetAxisZeroPos_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetAxisZeroPos_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetAxisZeroPos_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetAxisZeroPos_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetAxisZeroPos_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetAxisZeroPos_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetAxisZeroPos_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetAxisZeroPos_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetAxisZeroPos_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetAxisZeroPos_Response__init(msg: *mut SetAxisZeroPos_Response) -> bool;
    fn tl_ros2_interface__srv__SetAxisZeroPos_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetAxisZeroPos_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetAxisZeroPos_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetAxisZeroPos_Response>);
    fn tl_ros2_interface__srv__SetAxisZeroPos_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetAxisZeroPos_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetAxisZeroPos_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetAxisZeroPos_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAxisZeroPos_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetAxisZeroPos_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetAxisZeroPos_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetAxisZeroPos_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetAxisZeroPos_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetAxisZeroPos_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetAxisZeroPos_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetAxisZeroPos_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetAxisZeroPos_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetAxisZeroPos_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetAxisZeroPos_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetAxisZeroPos_Response() }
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

    // This member is not documented.
    #[allow(missing_docs)]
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


    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub tool_num: i32,


    // This member is not documented.
    #[allow(missing_docs)]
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


    // This member is not documented.
    #[allow(missing_docs)]
    pub tool_num: i32,


    // This member is not documented.
    #[allow(missing_docs)]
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ToolHandCalib_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__ToolHandCalib_Request__init(msg: *mut ToolHandCalib_Request) -> bool;
    fn tl_ros2_interface__srv__ToolHandCalib_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ToolHandCalib_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__ToolHandCalib_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ToolHandCalib_Request>);
    fn tl_ros2_interface__srv__ToolHandCalib_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ToolHandCalib_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<ToolHandCalib_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__ToolHandCalib_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ToolHandCalib_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tool_num: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub point_num: i32,

}



impl Default for ToolHandCalib_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__ToolHandCalib_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__ToolHandCalib_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ToolHandCalib_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ToolHandCalib_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ToolHandCalib_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ToolHandCalib_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ToolHandCalib_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ToolHandCalib_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/ToolHandCalib_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ToolHandCalib_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ToolHandCalib_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__ToolHandCalib_Response__init(msg: *mut ToolHandCalib_Response) -> bool;
    fn tl_ros2_interface__srv__ToolHandCalib_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<ToolHandCalib_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__ToolHandCalib_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<ToolHandCalib_Response>);
    fn tl_ros2_interface__srv__ToolHandCalib_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<ToolHandCalib_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<ToolHandCalib_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__ToolHandCalib_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ToolHandCalib_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for ToolHandCalib_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__ToolHandCalib_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__ToolHandCalib_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for ToolHandCalib_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ToolHandCalib_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ToolHandCalib_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__ToolHandCalib_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for ToolHandCalib_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for ToolHandCalib_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/ToolHandCalib_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__ToolHandCalib_Response() }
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub port: i32,


    // This member is not documented.
    #[allow(missing_docs)]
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


    // This member is not documented.
    #[allow(missing_docs)]
    pub input: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub master_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub addr: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: rosidl_runtime_rs::Sequence<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub master_id: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub addr: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub quantity: i32,


    // This member is not documented.
    #[allow(missing_docs)]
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


    // This member is not documented.
    #[allow(missing_docs)]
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
    /// 原坐标系：0=关节 1=直角 2=工具 3=用户
    pub origin_coord: i32,

    /// 目标坐标系：0=关节 1=直角 2=工具 3=用户
    pub target_coord: i32,

    /// 形态
    pub form: i32,

    /// 待转换坐标值 [0..6]：origin_coord=0 时为单位 度 的关节角；=1/2/3 时 [0..2] 单位: mm、[3..5] 单位: rad
    pub origin_pos: rosidl_runtime_rs::Sequence<f64>,

    /// 参考点（单位口径同 origin_pos）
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

    /// 转换后的坐标值，单位口径同 origin_pos（关节 度 / 位置 mm + 姿态 rad）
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
    /// 14 维目标点位容器（布局与单位见文件头说明）
    pub pos: rosidl_runtime_rs::Sequence<f64>,


    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDHParam_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetDHParam_Request__init(msg: *mut SetDHParam_Request) -> bool;
    fn tl_ros2_interface__srv__SetDHParam_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetDHParam_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetDHParam_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetDHParam_Request>);
    fn tl_ros2_interface__srv__SetDHParam_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetDHParam_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetDHParam_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetDHParam_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDHParam_Request {
    /// 单位见 RobotDHParam.msg
    pub param: super::super::msg::rmw::RobotDHParam,

}



impl Default for SetDHParam_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetDHParam_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetDHParam_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetDHParam_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDHParam_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDHParam_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDHParam_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetDHParam_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetDHParam_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetDHParam_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDHParam_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDHParam_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetDHParam_Response__init(msg: *mut SetDHParam_Response) -> bool;
    fn tl_ros2_interface__srv__SetDHParam_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetDHParam_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetDHParam_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetDHParam_Response>);
    fn tl_ros2_interface__srv__SetDHParam_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetDHParam_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetDHParam_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetDHParam_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDHParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetDHParam_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetDHParam_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetDHParam_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetDHParam_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDHParam_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDHParam_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetDHParam_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetDHParam_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetDHParam_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetDHParam_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetDHParam_Response() }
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

    /// 单位见 RobotDHParam.msg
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetAllJobFileName_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetAllJobFileName_Request__init(msg: *mut GetAllJobFileName_Request) -> bool;
    fn tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetAllJobFileName_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetAllJobFileName_Request>);
    fn tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetAllJobFileName_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetAllJobFileName_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetAllJobFileName_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJobFileName_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetAllJobFileName_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetAllJobFileName_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetAllJobFileName_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetAllJobFileName_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetAllJobFileName_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetAllJobFileName_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetAllJobFileName_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetAllJobFileName_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetAllJobFileName_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetAllJobFileName_Response__init(msg: *mut GetAllJobFileName_Response) -> bool;
    fn tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetAllJobFileName_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetAllJobFileName_Response>);
    fn tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetAllJobFileName_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetAllJobFileName_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetAllJobFileName_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJobFileName_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub robots_file: rosidl_runtime_rs::Sequence<super::super::msg::rmw::JobFileName>,

}



impl Default for GetAllJobFileName_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetAllJobFileName_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetAllJobFileName_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetAllJobFileName_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetAllJobFileName_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetAllJobFileName_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetAllJobFileName_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetAllJobFileName_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobRun_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__JobRun_Request__init(msg: *mut JobRun_Request) -> bool;
    fn tl_ros2_interface__srv__JobRun_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JobRun_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__JobRun_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JobRun_Request>);
    fn tl_ros2_interface__srv__JobRun_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JobRun_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<JobRun_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__JobRun_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobRun_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub job_name: rosidl_runtime_rs::String,

}



impl Default for JobRun_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__JobRun_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__JobRun_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JobRun_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobRun_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobRun_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobRun_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JobRun_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JobRun_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/JobRun_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobRun_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobRun_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__JobRun_Response__init(msg: *mut JobRun_Response) -> bool;
    fn tl_ros2_interface__srv__JobRun_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JobRun_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__JobRun_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JobRun_Response>);
    fn tl_ros2_interface__srv__JobRun_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JobRun_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<JobRun_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__JobRun_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobRun_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for JobRun_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__JobRun_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__JobRun_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JobRun_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobRun_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobRun_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobRun_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JobRun_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JobRun_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/JobRun_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobRun_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobInsertMove_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__JobInsertMove_Request__init(msg: *mut JobInsertMove_Request) -> bool;
    fn tl_ros2_interface__srv__JobInsertMove_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JobInsertMove_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__JobInsertMove_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JobInsertMove_Request>);
    fn tl_ros2_interface__srv__JobInsertMove_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JobInsertMove_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<JobInsertMove_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__JobInsertMove_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobInsertMove_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub line: i32,

    /// 单位见 MoveCommand.msg
    pub cmd: super::super::msg::rmw::MoveCommand,

}



impl Default for JobInsertMove_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__JobInsertMove_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__JobInsertMove_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JobInsertMove_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobInsertMove_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobInsertMove_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobInsertMove_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JobInsertMove_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JobInsertMove_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/JobInsertMove_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobInsertMove_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobInsertMove_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__JobInsertMove_Response__init(msg: *mut JobInsertMove_Response) -> bool;
    fn tl_ros2_interface__srv__JobInsertMove_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<JobInsertMove_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__JobInsertMove_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<JobInsertMove_Response>);
    fn tl_ros2_interface__srv__JobInsertMove_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<JobInsertMove_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<JobInsertMove_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__JobInsertMove_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobInsertMove_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for JobInsertMove_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__JobInsertMove_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__JobInsertMove_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for JobInsertMove_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobInsertMove_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobInsertMove_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__JobInsertMove_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for JobInsertMove_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for JobInsertMove_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/JobInsertMove_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__JobInsertMove_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetGlobalPos_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetGlobalPos_Request__init(msg: *mut SetGlobalPos_Request) -> bool;
    fn tl_ros2_interface__srv__SetGlobalPos_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetGlobalPos_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetGlobalPos_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetGlobalPos_Request>);
    fn tl_ros2_interface__srv__SetGlobalPos_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetGlobalPos_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetGlobalPos_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetGlobalPos_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGlobalPos_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pos_name: rosidl_runtime_rs::String,

    /// 14 维点位容器（布局与单位见文件头说明）
    pub pos_info: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for SetGlobalPos_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetGlobalPos_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetGlobalPos_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetGlobalPos_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetGlobalPos_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetGlobalPos_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetGlobalPos_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetGlobalPos_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetGlobalPos_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetGlobalPos_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetGlobalPos_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetGlobalPos_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetGlobalPos_Response__init(msg: *mut SetGlobalPos_Response) -> bool;
    fn tl_ros2_interface__srv__SetGlobalPos_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetGlobalPos_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetGlobalPos_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetGlobalPos_Response>);
    fn tl_ros2_interface__srv__SetGlobalPos_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetGlobalPos_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetGlobalPos_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetGlobalPos_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGlobalPos_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetGlobalPos_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetGlobalPos_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetGlobalPos_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetGlobalPos_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetGlobalPos_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetGlobalPos_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetGlobalPos_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetGlobalPos_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetGlobalPos_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetGlobalPos_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetGlobalPos_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetGlobalPos_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetGlobalPos_Request__init(msg: *mut GetGlobalPos_Request) -> bool;
    fn tl_ros2_interface__srv__GetGlobalPos_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetGlobalPos_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetGlobalPos_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetGlobalPos_Request>);
    fn tl_ros2_interface__srv__GetGlobalPos_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetGlobalPos_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetGlobalPos_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetGlobalPos_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetGlobalPos_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pos_name: rosidl_runtime_rs::String,

}



impl Default for GetGlobalPos_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetGlobalPos_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetGlobalPos_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetGlobalPos_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetGlobalPos_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetGlobalPos_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetGlobalPos_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetGlobalPos_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetGlobalPos_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetGlobalPos_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetGlobalPos_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetGlobalPos_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetGlobalPos_Response__init(msg: *mut GetGlobalPos_Response) -> bool;
    fn tl_ros2_interface__srv__GetGlobalPos_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetGlobalPos_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetGlobalPos_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetGlobalPos_Response>);
    fn tl_ros2_interface__srv__GetGlobalPos_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetGlobalPos_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetGlobalPos_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetGlobalPos_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetGlobalPos_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 14 维点位容器（布局与单位见文件头说明）
    pub pos: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetGlobalPos_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetGlobalPos_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetGlobalPos_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetGlobalPos_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetGlobalPos_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetGlobalPos_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetGlobalPos_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetGlobalPos_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetGlobalPos_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetGlobalPos_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetGlobalPos_Response() }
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
    /// 单位: 度/s（速度约束）
    pub vmax: rosidl_runtime_rs::Sequence<f64>,

    /// 单位: 度/s²（加速度约束）
    pub amax: rosidl_runtime_rs::Sequence<f64>,

    /// 单位: 度/s³（加加速度约束）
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

    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub is_continue: bool,

    /// 单位见 MoveCommand.msg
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotState_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetRobotState_Request__init(msg: *mut GetRobotState_Request) -> bool;
    fn tl_ros2_interface__srv__GetRobotState_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetRobotState_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetRobotState_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetRobotState_Request>);
    fn tl_ros2_interface__srv__GetRobotState_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetRobotState_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetRobotState_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetRobotState_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotState_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub channel: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stop: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub mode: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub interval: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub io_state: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub position: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub detail_motion_pos: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub pos_sum: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub io_port: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub optional: rosidl_runtime_rs::Sequence<rosidl_runtime_rs::String>,

}



impl Default for GetRobotState_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetRobotState_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetRobotState_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetRobotState_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotState_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotState_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotState_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetRobotState_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetRobotState_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetRobotState_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotState_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotState_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetRobotState_Response__init(msg: *mut GetRobotState_Response) -> bool;
    fn tl_ros2_interface__srv__GetRobotState_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetRobotState_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetRobotState_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetRobotState_Response>);
    fn tl_ros2_interface__srv__GetRobotState_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetRobotState_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetRobotState_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetRobotState_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotState_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for GetRobotState_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetRobotState_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetRobotState_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetRobotState_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotState_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotState_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetRobotState_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetRobotState_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetRobotState_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetRobotState_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetRobotState_Response() }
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
    /// 关节编号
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

    /// 单位见 RobotJointParam.msg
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetRobotJointParam_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetRobotJointParam_Request__init(msg: *mut SetRobotJointParam_Request) -> bool;
    fn tl_ros2_interface__srv__SetRobotJointParam_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetRobotJointParam_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetRobotJointParam_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetRobotJointParam_Request>);
    fn tl_ros2_interface__srv__SetRobotJointParam_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetRobotJointParam_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SetRobotJointParam_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetRobotJointParam_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetRobotJointParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: i32,

    /// 单位见 RobotJointParam.msg
    pub param: super::super::msg::rmw::RobotJointParam,

}



impl Default for SetRobotJointParam_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetRobotJointParam_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetRobotJointParam_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetRobotJointParam_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetRobotJointParam_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetRobotJointParam_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetRobotJointParam_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetRobotJointParam_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetRobotJointParam_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetRobotJointParam_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetRobotJointParam_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetRobotJointParam_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__SetRobotJointParam_Response__init(msg: *mut SetRobotJointParam_Response) -> bool;
    fn tl_ros2_interface__srv__SetRobotJointParam_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SetRobotJointParam_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__SetRobotJointParam_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SetRobotJointParam_Response>);
    fn tl_ros2_interface__srv__SetRobotJointParam_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SetRobotJointParam_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SetRobotJointParam_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__SetRobotJointParam_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetRobotJointParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for SetRobotJointParam_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__SetRobotJointParam_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__SetRobotJointParam_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SetRobotJointParam_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetRobotJointParam_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetRobotJointParam_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__SetRobotJointParam_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SetRobotJointParam_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SetRobotJointParam_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/SetRobotJointParam_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__SetRobotJointParam_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointTemperature_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetJointTemperature_Request__init(msg: *mut GetJointTemperature_Request) -> bool;
    fn tl_ros2_interface__srv__GetJointTemperature_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetJointTemperature_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetJointTemperature_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetJointTemperature_Request>);
    fn tl_ros2_interface__srv__GetJointTemperature_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetJointTemperature_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetJointTemperature_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetJointTemperature_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointTemperature_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetJointTemperature_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetJointTemperature_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetJointTemperature_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetJointTemperature_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointTemperature_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointTemperature_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointTemperature_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetJointTemperature_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetJointTemperature_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetJointTemperature_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointTemperature_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointTemperature_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetJointTemperature_Response__init(msg: *mut GetJointTemperature_Response) -> bool;
    fn tl_ros2_interface__srv__GetJointTemperature_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetJointTemperature_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetJointTemperature_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetJointTemperature_Response>);
    fn tl_ros2_interface__srv__GetJointTemperature_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetJointTemperature_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetJointTemperature_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetJointTemperature_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointTemperature_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub temperatures: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetJointTemperature_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetJointTemperature_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetJointTemperature_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetJointTemperature_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointTemperature_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointTemperature_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointTemperature_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetJointTemperature_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetJointTemperature_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetJointTemperature_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointTemperature_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointVoltage_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetJointVoltage_Request__init(msg: *mut GetJointVoltage_Request) -> bool;
    fn tl_ros2_interface__srv__GetJointVoltage_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetJointVoltage_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetJointVoltage_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetJointVoltage_Request>);
    fn tl_ros2_interface__srv__GetJointVoltage_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetJointVoltage_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetJointVoltage_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetJointVoltage_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointVoltage_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetJointVoltage_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetJointVoltage_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetJointVoltage_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetJointVoltage_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointVoltage_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointVoltage_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointVoltage_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetJointVoltage_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetJointVoltage_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetJointVoltage_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointVoltage_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointVoltage_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetJointVoltage_Response__init(msg: *mut GetJointVoltage_Response) -> bool;
    fn tl_ros2_interface__srv__GetJointVoltage_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetJointVoltage_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetJointVoltage_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetJointVoltage_Response>);
    fn tl_ros2_interface__srv__GetJointVoltage_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetJointVoltage_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetJointVoltage_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetJointVoltage_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointVoltage_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joint_voltage: rosidl_runtime_rs::Sequence<f64>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub positioner_voltage: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetJointVoltage_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetJointVoltage_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetJointVoltage_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetJointVoltage_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointVoltage_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointVoltage_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointVoltage_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetJointVoltage_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetJointVoltage_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetJointVoltage_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointVoltage_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetMotorCurrent_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetMotorCurrent_Request__init(msg: *mut GetMotorCurrent_Request) -> bool;
    fn tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMotorCurrent_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMotorCurrent_Request>);
    fn tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMotorCurrent_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMotorCurrent_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetMotorCurrent_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMotorCurrent_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetMotorCurrent_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetMotorCurrent_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetMotorCurrent_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMotorCurrent_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMotorCurrent_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMotorCurrent_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetMotorCurrent_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetMotorCurrent_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetMotorCurrent_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetMotorCurrent_Response__init(msg: *mut GetMotorCurrent_Response) -> bool;
    fn tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetMotorCurrent_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetMotorCurrent_Response>);
    fn tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetMotorCurrent_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetMotorCurrent_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetMotorCurrent_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMotorCurrent_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub motor_current: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetMotorCurrent_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetMotorCurrent_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetMotorCurrent_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetMotorCurrent_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetMotorCurrent_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetMotorCurrent_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetMotorCurrent_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetMotorCurrent_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointSoftwareVersion_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Request__init(msg: *mut GetJointSoftwareVersion_Request) -> bool;
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Request>);
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetJointSoftwareVersion_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointSoftwareVersion_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub axis_num: i32,

}



impl Default for GetJointSoftwareVersion_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetJointSoftwareVersion_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetJointSoftwareVersion_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetJointSoftwareVersion_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointSoftwareVersion_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointSoftwareVersion_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointSoftwareVersion_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetJointSoftwareVersion_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetJointSoftwareVersion_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetJointSoftwareVersion_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointSoftwareVersion_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointSoftwareVersion_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Response__init(msg: *mut GetJointSoftwareVersion_Response) -> bool;
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Response>);
    fn tl_ros2_interface__srv__GetJointSoftwareVersion_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetJointSoftwareVersion_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetJointSoftwareVersion_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointSoftwareVersion_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for GetJointSoftwareVersion_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetJointSoftwareVersion_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetJointSoftwareVersion_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetJointSoftwareVersion_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointSoftwareVersion_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointSoftwareVersion_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetJointSoftwareVersion_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetJointSoftwareVersion_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetJointSoftwareVersion_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetJointSoftwareVersion_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetJointSoftwareVersion_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__RestoreDefaultDHParam_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Request__init(msg: *mut RestoreDefaultDHParam_Request) -> bool;
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Request>);
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__RestoreDefaultDHParam_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RestoreDefaultDHParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_num: i32,

}



impl Default for RestoreDefaultDHParam_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__RestoreDefaultDHParam_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__RestoreDefaultDHParam_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RestoreDefaultDHParam_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__RestoreDefaultDHParam_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__RestoreDefaultDHParam_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__RestoreDefaultDHParam_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RestoreDefaultDHParam_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RestoreDefaultDHParam_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/RestoreDefaultDHParam_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__RestoreDefaultDHParam_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__RestoreDefaultDHParam_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Response__init(msg: *mut RestoreDefaultDHParam_Response) -> bool;
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Response>);
    fn tl_ros2_interface__srv__RestoreDefaultDHParam_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<RestoreDefaultDHParam_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__RestoreDefaultDHParam_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RestoreDefaultDHParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for RestoreDefaultDHParam_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__RestoreDefaultDHParam_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__RestoreDefaultDHParam_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for RestoreDefaultDHParam_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__RestoreDefaultDHParam_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__RestoreDefaultDHParam_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__RestoreDefaultDHParam_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for RestoreDefaultDHParam_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for RestoreDefaultDHParam_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/RestoreDefaultDHParam_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__RestoreDefaultDHParam_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__LogDownload_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__LogDownload_Request__init(msg: *mut LogDownload_Request) -> bool;
    fn tl_ros2_interface__srv__LogDownload_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LogDownload_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__LogDownload_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LogDownload_Request>);
    fn tl_ros2_interface__srv__LogDownload_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LogDownload_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<LogDownload_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__LogDownload_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LogDownload_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub count: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub directory_path: rosidl_runtime_rs::String,

}



impl Default for LogDownload_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__LogDownload_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__LogDownload_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LogDownload_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__LogDownload_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__LogDownload_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__LogDownload_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LogDownload_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LogDownload_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/LogDownload_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__LogDownload_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__LogDownload_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__LogDownload_Response__init(msg: *mut LogDownload_Response) -> bool;
    fn tl_ros2_interface__srv__LogDownload_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<LogDownload_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__LogDownload_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<LogDownload_Response>);
    fn tl_ros2_interface__srv__LogDownload_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<LogDownload_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<LogDownload_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__LogDownload_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LogDownload_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for LogDownload_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__LogDownload_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__LogDownload_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for LogDownload_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__LogDownload_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__LogDownload_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__LogDownload_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for LogDownload_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for LogDownload_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/LogDownload_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__LogDownload_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosTransform_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetPosTransform_Request__init(msg: *mut GetPosTransform_Request) -> bool;
    fn tl_ros2_interface__srv__GetPosTransform_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetPosTransform_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetPosTransform_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetPosTransform_Request>);
    fn tl_ros2_interface__srv__GetPosTransform_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetPosTransform_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetPosTransform_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetPosTransform_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosTransform_Request {
    /// 输入姿态量：欧拉角 单位: rad；四元数/旋转矩阵分量 无量纲
    pub input: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetPosTransform_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetPosTransform_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetPosTransform_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetPosTransform_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosTransform_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosTransform_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosTransform_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetPosTransform_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetPosTransform_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetPosTransform_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosTransform_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosTransform_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetPosTransform_Response__init(msg: *mut GetPosTransform_Response) -> bool;
    fn tl_ros2_interface__srv__GetPosTransform_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetPosTransform_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetPosTransform_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetPosTransform_Response>);
    fn tl_ros2_interface__srv__GetPosTransform_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetPosTransform_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetPosTransform_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetPosTransform_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosTransform_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 输出姿态量：欧拉角 单位: rad；四元数/旋转矩阵分量 无量纲
    pub output: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetPosTransform_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetPosTransform_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetPosTransform_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetPosTransform_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosTransform_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosTransform_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetPosTransform_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetPosTransform_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetPosTransform_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetPosTransform_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetPosTransform_Response() }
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

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub addr: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gateway: rosidl_runtime_rs::String,


    // This member is not documented.
    #[allow(missing_docs)]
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
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMotorTorque_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Request__init(msg: *mut GetCurrentMotorTorque_Request) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Request>);
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentMotorTorque_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMotorTorque_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentMotorTorque_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentMotorTorque_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentMotorTorque_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentMotorTorque_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMotorTorque_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentMotorTorque_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentMotorTorque_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMotorTorque_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMotorTorque_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Response__init(msg: *mut GetCurrentMotorTorque_Response) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Response>);
    fn tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentMotorTorque_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentMotorTorque_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMotorTorque_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 单位: %（机器人扭矩，长度 7）
    pub motor_torque: rosidl_runtime_rs::Sequence<i32>,

    /// 单位: %（外部轴扭矩，长度 5）
    pub motor_torque_sync: rosidl_runtime_rs::Sequence<i32>,

}



impl Default for GetCurrentMotorTorque_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentMotorTorque_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentMotorTorque_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentMotorTorque_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMotorTorque_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentMotorTorque_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentMotorTorque_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentMotorTorque_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__init(msg: *mut GetCurrentLineJointSpeed_Request) -> bool;
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Request>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Request>);
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentLineJointSpeed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentLineJointSpeed_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentLineJointSpeed_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentLineJointSpeed_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentLineJointSpeed_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentLineJointSpeed_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__init(msg: *mut GetCurrentLineJointSpeed_Response) -> bool;
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Response>, size: usize) -> bool;
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Response>);
    fn tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<GetCurrentLineJointSpeed_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentLineJointSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

    /// 单位: mm/s（末端线速度）
    pub line_speed: f64,

    /// 单位: 度/s（关节速度，长度 5）
    pub joint_speed: rosidl_runtime_rs::Sequence<f64>,

    /// 单位: 度/s（外部轴速度，长度 5）
    pub joint_speed_sync: rosidl_runtime_rs::Sequence<f64>,

}



impl Default for GetCurrentLineJointSpeed_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for GetCurrentLineJointSpeed_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for GetCurrentLineJointSpeed_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for GetCurrentLineJointSpeed_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/srv/GetCurrentLineJointSpeed_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__TrackPlayback() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__TrackPlayback
#[allow(missing_docs, non_camel_case_types)]
pub struct TrackPlayback;

impl rosidl_runtime_rs::Service for TrackPlayback {
    type Request = TrackPlayback_Request;
    type Response = TrackPlayback_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__TrackPlayback() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetAxisZeroPos() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetAxisZeroPos
#[allow(missing_docs, non_camel_case_types)]
pub struct SetAxisZeroPos;

impl rosidl_runtime_rs::Service for SetAxisZeroPos {
    type Request = SetAxisZeroPos_Request;
    type Response = SetAxisZeroPos_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetAxisZeroPos() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__ToolHandCalib() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__ToolHandCalib
#[allow(missing_docs, non_camel_case_types)]
pub struct ToolHandCalib;

impl rosidl_runtime_rs::Service for ToolHandCalib {
    type Request = ToolHandCalib_Request;
    type Response = ToolHandCalib_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__ToolHandCalib() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetDHParam() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetDHParam
#[allow(missing_docs, non_camel_case_types)]
pub struct SetDHParam;

impl rosidl_runtime_rs::Service for SetDHParam {
    type Request = SetDHParam_Request;
    type Response = SetDHParam_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetDHParam() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetAllJobFileName() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetAllJobFileName
#[allow(missing_docs, non_camel_case_types)]
pub struct GetAllJobFileName;

impl rosidl_runtime_rs::Service for GetAllJobFileName {
    type Request = GetAllJobFileName_Request;
    type Response = GetAllJobFileName_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetAllJobFileName() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__JobRun() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__JobRun
#[allow(missing_docs, non_camel_case_types)]
pub struct JobRun;

impl rosidl_runtime_rs::Service for JobRun {
    type Request = JobRun_Request;
    type Response = JobRun_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__JobRun() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__JobInsertMove() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__JobInsertMove
#[allow(missing_docs, non_camel_case_types)]
pub struct JobInsertMove;

impl rosidl_runtime_rs::Service for JobInsertMove {
    type Request = JobInsertMove_Request;
    type Response = JobInsertMove_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__JobInsertMove() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetGlobalPos() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetGlobalPos
#[allow(missing_docs, non_camel_case_types)]
pub struct SetGlobalPos;

impl rosidl_runtime_rs::Service for SetGlobalPos {
    type Request = SetGlobalPos_Request;
    type Response = SetGlobalPos_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetGlobalPos() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetGlobalPos() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetGlobalPos
#[allow(missing_docs, non_camel_case_types)]
pub struct GetGlobalPos;

impl rosidl_runtime_rs::Service for GetGlobalPos {
    type Request = GetGlobalPos_Request;
    type Response = GetGlobalPos_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetGlobalPos() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetRobotState() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetRobotState
#[allow(missing_docs, non_camel_case_types)]
pub struct GetRobotState;

impl rosidl_runtime_rs::Service for GetRobotState {
    type Request = GetRobotState_Request;
    type Response = GetRobotState_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetRobotState() }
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
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetRobotJointParam() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__SetRobotJointParam
#[allow(missing_docs, non_camel_case_types)]
pub struct SetRobotJointParam;

impl rosidl_runtime_rs::Service for SetRobotJointParam {
    type Request = SetRobotJointParam_Request;
    type Response = SetRobotJointParam_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__SetRobotJointParam() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetJointTemperature() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetJointTemperature
#[allow(missing_docs, non_camel_case_types)]
pub struct GetJointTemperature;

impl rosidl_runtime_rs::Service for GetJointTemperature {
    type Request = GetJointTemperature_Request;
    type Response = GetJointTemperature_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetJointTemperature() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetJointVoltage() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetJointVoltage
#[allow(missing_docs, non_camel_case_types)]
pub struct GetJointVoltage;

impl rosidl_runtime_rs::Service for GetJointVoltage {
    type Request = GetJointVoltage_Request;
    type Response = GetJointVoltage_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetJointVoltage() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetMotorCurrent() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetMotorCurrent
#[allow(missing_docs, non_camel_case_types)]
pub struct GetMotorCurrent;

impl rosidl_runtime_rs::Service for GetMotorCurrent {
    type Request = GetMotorCurrent_Request;
    type Response = GetMotorCurrent_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetMotorCurrent() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetJointSoftwareVersion() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetJointSoftwareVersion
#[allow(missing_docs, non_camel_case_types)]
pub struct GetJointSoftwareVersion;

impl rosidl_runtime_rs::Service for GetJointSoftwareVersion {
    type Request = GetJointSoftwareVersion_Request;
    type Response = GetJointSoftwareVersion_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetJointSoftwareVersion() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__RestoreDefaultDHParam() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__RestoreDefaultDHParam
#[allow(missing_docs, non_camel_case_types)]
pub struct RestoreDefaultDHParam;

impl rosidl_runtime_rs::Service for RestoreDefaultDHParam {
    type Request = RestoreDefaultDHParam_Request;
    type Response = RestoreDefaultDHParam_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__RestoreDefaultDHParam() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__LogDownload() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__LogDownload
#[allow(missing_docs, non_camel_case_types)]
pub struct LogDownload;

impl rosidl_runtime_rs::Service for LogDownload {
    type Request = LogDownload_Request;
    type Response = LogDownload_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__LogDownload() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetPosTransform() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetPosTransform
#[allow(missing_docs, non_camel_case_types)]
pub struct GetPosTransform;

impl rosidl_runtime_rs::Service for GetPosTransform {
    type Request = GetPosTransform_Request;
    type Response = GetPosTransform_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetPosTransform() }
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




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentMotorTorque() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentMotorTorque
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCurrentMotorTorque;

impl rosidl_runtime_rs::Service for GetCurrentMotorTorque {
    type Request = GetCurrentMotorTorque_Request;
    type Response = GetCurrentMotorTorque_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentMotorTorque() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentLineJointSpeed() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__srv__GetCurrentLineJointSpeed
#[allow(missing_docs, non_camel_case_types)]
pub struct GetCurrentLineJointSpeed;

impl rosidl_runtime_rs::Service for GetCurrentLineJointSpeed {
    type Request = GetCurrentLineJointSpeed_Request;
    type Response = GetCurrentLineJointSpeed_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__srv__GetCurrentLineJointSpeed() }
    }
}


