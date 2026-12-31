
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_Goal() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_Goal__init(msg: *mut Move_Goal) -> bool;
    fn tl_ros2_interface__action__Move_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_Goal>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_Goal>);
    fn tl_ros2_interface__action__Move_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_Goal>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_Goal {
    /// Goal
    /// 运动指令；target_pos_value 必须为 14 维
    pub command: super::super::msg::rmw::MoveCommand,

    /// 超时秒数；<=0 时使用节点参数 motion_action_timeout
    pub timeout_sec: f64,

}



impl Default for Move_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_Goal__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_Goal() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_Result() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_Result__init(msg: *mut Move_Result) -> bool;
    fn tl_ros2_interface__action__Move_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_Result>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_Result>);
    fn tl_ros2_interface__action__Move_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_Result>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for Move_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_Result__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_Result where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_Result() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_Feedback__init(msg: *mut Move_Feedback) -> bool;
    fn tl_ros2_interface__action__Move_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_Feedback>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_Feedback>);
    fn tl_ros2_interface__action__Move_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_Feedback>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_Feedback {
    /// 0.0–1.0；-1 表示当前坐标系无法计算
    pub progress: f64,

    /// 来自 MCS 状态流；无流时为零值
    pub current_pose: super::super::msg::rmw::CartesianPose,

    /// RUNNING / STOP / PAUSE
    pub state: rosidl_runtime_rs::String,

}



impl Default for Move_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_Feedback__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_Feedback() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_FeedbackMessage__init(msg: *mut Move_FeedbackMessage) -> bool;
    fn tl_ros2_interface__action__Move_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_FeedbackMessage>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_FeedbackMessage>);
    fn tl_ros2_interface__action__Move_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_FeedbackMessage>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::Move_Feedback,

}



impl Default for Move_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_FeedbackMessage() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_Goal() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_Goal__init(msg: *mut PlayTrack_Goal) -> bool;
    fn tl_ros2_interface__action__PlayTrack_Goal__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Goal>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_Goal__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Goal>);
    fn tl_ros2_interface__action__PlayTrack_Goal__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_Goal>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Goal>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_Goal
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_Goal {
    /// Goal
    /// 回放速度百分比 1–100
    pub vel: i32,

    /// 超时秒数；<=0 时使用节点参数 track_action_timeout
    pub timeout_sec: f64,

}



impl Default for PlayTrack_Goal {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_Goal__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_Goal__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_Goal {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Goal__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Goal__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Goal__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_Goal {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_Goal where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_Goal";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_Goal() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_Result() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_Result__init(msg: *mut PlayTrack_Result) -> bool;
    fn tl_ros2_interface__action__PlayTrack_Result__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Result>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_Result__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Result>);
    fn tl_ros2_interface__action__PlayTrack_Result__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_Result>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Result>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_Result
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_Result {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: rosidl_runtime_rs::String,

}



impl Default for PlayTrack_Result {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_Result__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_Result__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_Result {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Result__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Result__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Result__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_Result {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_Result where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_Result";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_Result() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_Feedback() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_Feedback__init(msg: *mut PlayTrack_Feedback) -> bool;
    fn tl_ros2_interface__action__PlayTrack_Feedback__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Feedback>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_Feedback__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Feedback>);
    fn tl_ros2_interface__action__PlayTrack_Feedback__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_Feedback>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_Feedback>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_Feedback
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_Feedback {
    /// 控制器不提供回放进度，固定为 -1
    pub progress: f64,

    /// RUNNING / STOP / PAUSE
    pub state: rosidl_runtime_rs::String,

}



impl Default for PlayTrack_Feedback {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_Feedback__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_Feedback__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_Feedback {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Feedback__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Feedback__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_Feedback__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_Feedback {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_Feedback where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_Feedback";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_Feedback() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_FeedbackMessage() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_FeedbackMessage__init(msg: *mut PlayTrack_FeedbackMessage) -> bool;
    fn tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_FeedbackMessage>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_FeedbackMessage>);
    fn tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_FeedbackMessage>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_FeedbackMessage>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_FeedbackMessage
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_FeedbackMessage {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub feedback: super::super::action::rmw::PlayTrack_Feedback,

}



impl Default for PlayTrack_FeedbackMessage {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_FeedbackMessage__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_FeedbackMessage__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_FeedbackMessage {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_FeedbackMessage {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_FeedbackMessage where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_FeedbackMessage";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_FeedbackMessage() }
  }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_SendGoal_Request__init(msg: *mut Move_SendGoal_Request) -> bool;
    fn tl_ros2_interface__action__Move_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_SendGoal_Request>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_SendGoal_Request>);
    fn tl_ros2_interface__action__Move_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_SendGoal_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::Move_Goal,

}



impl Default for Move_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_SendGoal_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_SendGoal_Response__init(msg: *mut Move_SendGoal_Response) -> bool;
    fn tl_ros2_interface__action__Move_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_SendGoal_Response>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_SendGoal_Response>);
    fn tl_ros2_interface__action__Move_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_SendGoal_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for Move_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_SendGoal_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_GetResult_Request__init(msg: *mut Move_GetResult_Request) -> bool;
    fn tl_ros2_interface__action__Move_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_GetResult_Request>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_GetResult_Request>);
    fn tl_ros2_interface__action__Move_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_GetResult_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for Move_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_GetResult_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__Move_GetResult_Response__init(msg: *mut Move_GetResult_Response) -> bool;
    fn tl_ros2_interface__action__Move_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<Move_GetResult_Response>, size: usize) -> bool;
    fn tl_ros2_interface__action__Move_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<Move_GetResult_Response>);
    fn tl_ros2_interface__action__Move_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<Move_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<Move_GetResult_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__action__Move_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Move_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::Move_Result,

}



impl Default for Move_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__Move_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__Move_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for Move_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__Move_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for Move_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for Move_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/Move_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__Move_GetResult_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_SendGoal_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Request__init(msg: *mut PlayTrack_SendGoal_Request) -> bool;
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Request>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Request>);
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_SendGoal_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_SendGoal_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,


    // This member is not documented.
    #[allow(missing_docs)]
    pub goal: super::super::action::rmw::PlayTrack_Goal,

}



impl Default for PlayTrack_SendGoal_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_SendGoal_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_SendGoal_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_SendGoal_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_SendGoal_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_SendGoal_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_SendGoal_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_SendGoal_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_SendGoal_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Response__init(msg: *mut PlayTrack_SendGoal_Response) -> bool;
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Response>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Response>);
    fn tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_SendGoal_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_SendGoal_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_SendGoal_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub accepted: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub stamp: builtin_interfaces::msg::rmw::Time,

}



impl Default for PlayTrack_SendGoal_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_SendGoal_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_SendGoal_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_SendGoal_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_SendGoal_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_SendGoal_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_SendGoal_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_SendGoal_Response() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_GetResult_Request() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_GetResult_Request__init(msg: *mut PlayTrack_GetResult_Request) -> bool;
    fn tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Request>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Request>);
    fn tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Request>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_GetResult_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_GetResult_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub goal_id: unique_identifier_msgs::msg::rmw::UUID,

}



impl Default for PlayTrack_GetResult_Request {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_GetResult_Request__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_GetResult_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_GetResult_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_GetResult_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_GetResult_Request where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_GetResult_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_GetResult_Request() }
  }
}


#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_GetResult_Response() -> *const std::ffi::c_void;
}

#[link(name = "tl_ros2_interface__rosidl_generator_c")]
extern "C" {
    fn tl_ros2_interface__action__PlayTrack_GetResult_Response__init(msg: *mut PlayTrack_GetResult_Response) -> bool;
    fn tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Response>, size: usize) -> bool;
    fn tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Response>);
    fn tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<PlayTrack_GetResult_Response>) -> bool;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_GetResult_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct PlayTrack_GetResult_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: i8,


    // This member is not documented.
    #[allow(missing_docs)]
    pub result: super::super::action::rmw::PlayTrack_Result,

}



impl Default for PlayTrack_GetResult_Response {
  fn default() -> Self {
    unsafe {
      let mut msg = std::mem::zeroed();
      if !tl_ros2_interface__action__PlayTrack_GetResult_Response__init(&mut msg as *mut _) {
        panic!("Call to tl_ros2_interface__action__PlayTrack_GetResult_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for PlayTrack_GetResult_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for PlayTrack_GetResult_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for PlayTrack_GetResult_Response where Self: Sized {
  const TYPE_NAME: &'static str = "tl_ros2_interface/action/PlayTrack_GetResult_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__tl_ros2_interface__action__PlayTrack_GetResult_Response() }
  }
}






#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__Move_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__action__Move_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct Move_SendGoal;

impl rosidl_runtime_rs::Service for Move_SendGoal {
    type Request = Move_SendGoal_Request;
    type Response = Move_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__Move_SendGoal() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__Move_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__action__Move_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct Move_GetResult;

impl rosidl_runtime_rs::Service for Move_GetResult {
    type Request = Move_GetResult_Request;
    type Response = Move_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__Move_GetResult() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__PlayTrack_SendGoal() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_SendGoal
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayTrack_SendGoal;

impl rosidl_runtime_rs::Service for PlayTrack_SendGoal {
    type Request = PlayTrack_SendGoal_Request;
    type Response = PlayTrack_SendGoal_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__PlayTrack_SendGoal() }
    }
}




#[link(name = "tl_ros2_interface__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__PlayTrack_GetResult() -> *const std::ffi::c_void;
}

// Corresponds to tl_ros2_interface__action__PlayTrack_GetResult
#[allow(missing_docs, non_camel_case_types)]
pub struct PlayTrack_GetResult;

impl rosidl_runtime_rs::Service for PlayTrack_GetResult {
    type Request = PlayTrack_GetResult_Request;
    type Response = PlayTrack_GetResult_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__tl_ros2_interface__action__PlayTrack_GetResult() }
    }
}


