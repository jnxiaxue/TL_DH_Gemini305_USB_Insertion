#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to tl_ros2_interface__srv__SetSpeed_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetSpeed_Request {
    /// 单位: %（范围 0~100，tl_driver 侧校验）
    pub speed: f64,

}



impl Default for SetSpeed_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetSpeed_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetSpeed_Request {
  type RmwMsg = super::srv::rmw::SetSpeed_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        speed: msg.speed,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      speed: msg.speed,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      speed: msg.speed,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetSpeed_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetSpeed_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetSpeed_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetSpeed_Response {
  type RmwMsg = super::srv::rmw::SetSpeed_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetSpeed_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSpeed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetSpeed_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetSpeed_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetSpeed_Request {
  type RmwMsg = super::srv::rmw::GetSpeed_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetSpeed_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 单位: %（0~100）
    pub speed: f64,

}



impl Default for GetSpeed_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetSpeed_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetSpeed_Response {
  type RmwMsg = super::srv::rmw::GetSpeed_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        speed: msg.speed,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      speed: msg.speed,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      speed: msg.speed,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__Jogging_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::Jogging_Request::default())
  }
}

impl rosidl_runtime_rs::Message for Jogging_Request {
  type RmwMsg = super::srv::rmw::Jogging_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        axis: msg.axis,
        direction: msg.direction,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      axis: msg.axis,
      direction: msg.direction,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      axis: msg.axis,
      direction: msg.direction,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__Jogging_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Jogging_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for Jogging_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::Jogging_Response::default())
  }
}

impl rosidl_runtime_rs::Message for Jogging_Response {
  type RmwMsg = super::srv::rmw::Jogging_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetDragMode_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDragMode_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub mode: i32,

}



impl Default for SetDragMode_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetDragMode_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetDragMode_Request {
  type RmwMsg = super::srv::rmw::SetDragMode_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        mode: msg.mode,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      mode: msg.mode,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      mode: msg.mode,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetDragMode_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDragMode_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetDragMode_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetDragMode_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetDragMode_Response {
  type RmwMsg = super::srv::rmw::SetDragMode_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__TrackSave_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackSave_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub traj_name: std::string::String,

}



impl Default for TrackSave_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::TrackSave_Request::default())
  }
}

impl rosidl_runtime_rs::Message for TrackSave_Request {
  type RmwMsg = super::srv::rmw::TrackSave_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        traj_name: msg.traj_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        traj_name: msg.traj_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      traj_name: msg.traj_name.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__TrackSave_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackSave_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for TrackSave_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::TrackSave_Response::default())
  }
}

impl rosidl_runtime_rs::Message for TrackSave_Response {
  type RmwMsg = super::srv::rmw::TrackSave_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__TrackPlayback_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackPlayback_Request {
    /// 回放速度（SDK 头 track_record_playback 仅写「速度」，未标注单位）
    pub vel: i32,

}



impl Default for TrackPlayback_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::TrackPlayback_Request::default())
  }
}

impl rosidl_runtime_rs::Message for TrackPlayback_Request {
  type RmwMsg = super::srv::rmw::TrackPlayback_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        vel: msg.vel,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      vel: msg.vel,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      vel: msg.vel,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__TrackPlayback_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct TrackPlayback_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for TrackPlayback_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::TrackPlayback_Response::default())
  }
}

impl rosidl_runtime_rs::Message for TrackPlayback_Response {
  type RmwMsg = super::srv::rmw::TrackPlayback_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetToolParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetToolParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub tool_num: i32,

    /// 单位见 ToolParam.msg
    pub param: super::msg::ToolParam,

}



impl Default for SetToolParam_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetToolParam_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetToolParam_Request {
  type RmwMsg = super::srv::rmw::SetToolParam_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        tool_num: msg.tool_num,
        param: super::msg::ToolParam::into_rmw_message(std::borrow::Cow::Owned(msg.param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      tool_num: msg.tool_num,
        param: super::msg::ToolParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      tool_num: msg.tool_num,
      param: super::msg::ToolParam::from_rmw_message(msg.param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetToolParam_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetToolParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetToolParam_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetToolParam_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetToolParam_Response {
  type RmwMsg = super::srv::rmw::SetToolParam_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetUserCoord_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetUserCoord_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub user_num: i32,

    /// pos.position 单位: mm，pos.rpy 单位: rad
    pub pos: super::msg::CartesianPose,

}



impl Default for SetUserCoord_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetUserCoord_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetUserCoord_Request {
  type RmwMsg = super::srv::rmw::SetUserCoord_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        user_num: msg.user_num,
        pos: super::msg::CartesianPose::into_rmw_message(std::borrow::Cow::Owned(msg.pos)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      user_num: msg.user_num,
        pos: super::msg::CartesianPose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pos)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      user_num: msg.user_num,
      pos: super::msg::CartesianPose::from_rmw_message(msg.pos),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetUserCoord_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetUserCoord_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetUserCoord_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetUserCoord_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetUserCoord_Response {
  type RmwMsg = super::srv::rmw::SetUserCoord_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetAxisZeroPos_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAxisZeroPos_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub axis: i32,

}



impl Default for SetAxisZeroPos_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetAxisZeroPos_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetAxisZeroPos_Request {
  type RmwMsg = super::srv::rmw::SetAxisZeroPos_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        axis: msg.axis,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      axis: msg.axis,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      axis: msg.axis,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetAxisZeroPos_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetAxisZeroPos_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetAxisZeroPos_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetAxisZeroPos_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetAxisZeroPos_Response {
  type RmwMsg = super::srv::rmw::SetAxisZeroPos_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetCurrentCoord_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentCoord_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub coord: i32,

}



impl Default for SetCurrentCoord_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetCurrentCoord_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetCurrentCoord_Request {
  type RmwMsg = super::srv::rmw::SetCurrentCoord_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        coord: msg.coord,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      coord: msg.coord,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      coord: msg.coord,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetCurrentCoord_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentCoord_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetCurrentCoord_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetCurrentCoord_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetCurrentCoord_Response {
  type RmwMsg = super::srv::rmw::SetCurrentCoord_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentCoord_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentCoord_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentCoord_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentCoord_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentCoord_Request {
  type RmwMsg = super::srv::rmw::GetCurrentCoord_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentCoord_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentCoord_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub coord: i32,

}



impl Default for GetCurrentCoord_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentCoord_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentCoord_Response {
  type RmwMsg = super::srv::rmw::GetCurrentCoord_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        coord: msg.coord,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      coord: msg.coord,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      coord: msg.coord,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetCoordNum_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetCoordNum_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetCoordNum_Request {
  type RmwMsg = super::srv::rmw::SetCoordNum_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        tool_num: msg.tool_num,
        user_num: msg.user_num,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      tool_num: msg.tool_num,
      user_num: msg.user_num,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      tool_num: msg.tool_num,
      user_num: msg.user_num,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetCoordNum_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCoordNum_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetCoordNum_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetCoordNum_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetCoordNum_Response {
  type RmwMsg = super::srv::rmw::SetCoordNum_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCoordNum_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCoordNum_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCoordNum_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCoordNum_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetCoordNum_Request {
  type RmwMsg = super::srv::rmw::GetCoordNum_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCoordNum_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCoordNum_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub tool_num: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub user_num: i32,

}



impl Default for GetCoordNum_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCoordNum_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetCoordNum_Response {
  type RmwMsg = super::srv::rmw::GetCoordNum_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        tool_num: msg.tool_num,
        user_num: msg.user_num,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      tool_num: msg.tool_num,
      user_num: msg.user_num,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      tool_num: msg.tool_num,
      user_num: msg.user_num,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__ToolHandCalib_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ToolHandCalib_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ToolHandCalib_Request {
  type RmwMsg = super::srv::rmw::ToolHandCalib_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        tool_num: msg.tool_num,
        point_num: msg.point_num,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      tool_num: msg.tool_num,
      point_num: msg.point_num,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      tool_num: msg.tool_num,
      point_num: msg.point_num,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__ToolHandCalib_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ToolHandCalib_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for ToolHandCalib_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ToolHandCalib_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ToolHandCalib_Response {
  type RmwMsg = super::srv::rmw::ToolHandCalib_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetDigitalOutput_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetDigitalOutput_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetDigitalOutput_Request {
  type RmwMsg = super::srv::rmw::SetDigitalOutput_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        port: msg.port,
        value: msg.value,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      port: msg.port,
      value: msg.value,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      port: msg.port,
      value: msg.value,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetDigitalOutput_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDigitalOutput_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetDigitalOutput_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetDigitalOutput_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetDigitalOutput_Response {
  type RmwMsg = super::srv::rmw::SetDigitalOutput_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetDigitalInputOutput_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDigitalInputOutput_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetDigitalInputOutput_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetDigitalInputOutput_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetDigitalInputOutput_Request {
  type RmwMsg = super::srv::rmw::GetDigitalInputOutput_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetDigitalInputOutput_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDigitalInputOutput_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub input: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub output: Vec<i32>,

}



impl Default for GetDigitalInputOutput_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetDigitalInputOutput_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetDigitalInputOutput_Response {
  type RmwMsg = super::srv::rmw::GetDigitalInputOutput_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        input: msg.input.into(),
        output: msg.output.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        input: msg.input.as_slice().into(),
        output: msg.output.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      input: msg.input
          .into_iter()
          .collect(),
      output: msg.output
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__ModbusWrite_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub data: Vec<i32>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub master_param: super::msg::ModbusMasterParam,

}



impl Default for ModbusWrite_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ModbusWrite_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusWrite_Request {
  type RmwMsg = super::srv::rmw::ModbusWrite_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        master_id: msg.master_id,
        addr: msg.addr,
        data: msg.data.into(),
        master_param: super::msg::ModbusMasterParam::into_rmw_message(std::borrow::Cow::Owned(msg.master_param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      master_id: msg.master_id,
      addr: msg.addr,
        data: msg.data.as_slice().into(),
        master_param: super::msg::ModbusMasterParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.master_param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      master_id: msg.master_id,
      addr: msg.addr,
      data: msg.data
          .into_iter()
          .collect(),
      master_param: super::msg::ModbusMasterParam::from_rmw_message(msg.master_param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__ModbusWrite_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusWrite_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for ModbusWrite_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ModbusWrite_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusWrite_Response {
  type RmwMsg = super::srv::rmw::ModbusWrite_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__ModbusRead_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub master_param: super::msg::ModbusMasterParam,

}



impl Default for ModbusRead_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ModbusRead_Request::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusRead_Request {
  type RmwMsg = super::srv::rmw::ModbusRead_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        master_id: msg.master_id,
        addr: msg.addr,
        quantity: msg.quantity,
        master_param: super::msg::ModbusMasterParam::into_rmw_message(std::borrow::Cow::Owned(msg.master_param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      master_id: msg.master_id,
      addr: msg.addr,
      quantity: msg.quantity,
        master_param: super::msg::ModbusMasterParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.master_param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      master_id: msg.master_id,
      addr: msg.addr,
      quantity: msg.quantity,
      master_param: super::msg::ModbusMasterParam::from_rmw_message(msg.master_param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__ModbusRead_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct ModbusRead_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub data: Vec<i32>,

}



impl Default for ModbusRead_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::ModbusRead_Response::default())
  }
}

impl rosidl_runtime_rs::Message for ModbusRead_Response {
  type RmwMsg = super::srv::rmw::ModbusRead_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        data: msg.data.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        data: msg.data.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      data: msg.data
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__CoordTransform_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CoordTransform_Request {
    /// 原坐标系：0=关节 1=直角 2=工具 3=用户
    pub origin_coord: i32,

    /// 目标坐标系：0=关节 1=直角 2=工具 3=用户
    pub target_coord: i32,

    /// 形态
    pub form: i32,

    /// 待转换坐标值 [0..6]：origin_coord=0 时为单位 度 的关节角；=1/2/3 时 [0..2] 单位: mm、[3..5] 单位: rad
    pub origin_pos: Vec<f64>,

    /// 参考点（单位口径同 origin_pos）
    pub reference_pos: Vec<f64>,

}



impl Default for CoordTransform_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::CoordTransform_Request::default())
  }
}

impl rosidl_runtime_rs::Message for CoordTransform_Request {
  type RmwMsg = super::srv::rmw::CoordTransform_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        origin_coord: msg.origin_coord,
        target_coord: msg.target_coord,
        form: msg.form,
        origin_pos: msg.origin_pos.into(),
        reference_pos: msg.reference_pos.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      origin_coord: msg.origin_coord,
      target_coord: msg.target_coord,
      form: msg.form,
        origin_pos: msg.origin_pos.as_slice().into(),
        reference_pos: msg.reference_pos.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      origin_coord: msg.origin_coord,
      target_coord: msg.target_coord,
      form: msg.form,
      origin_pos: msg.origin_pos
          .into_iter()
          .collect(),
      reference_pos: msg.reference_pos
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__CoordTransform_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct CoordTransform_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 转换后的坐标值，单位口径同 origin_pos（关节 度 / 位置 mm + 姿态 rad）
    pub target_pos: Vec<f64>,

}



impl Default for CoordTransform_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::CoordTransform_Response::default())
  }
}

impl rosidl_runtime_rs::Message for CoordTransform_Response {
  type RmwMsg = super::srv::rmw::CoordTransform_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        target_pos: msg.target_pos.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        target_pos: msg.target_pos.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      target_pos: msg.target_pos
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetPosReachable_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosReachable_Request {
    /// 14 维目标点位容器（布局与单位见文件头说明）
    pub pos: Vec<f64>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub move_type: std::string::String,

}



impl Default for GetPosReachable_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetPosReachable_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetPosReachable_Request {
  type RmwMsg = super::srv::rmw::GetPosReachable_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pos: msg.pos.into(),
        move_type: msg.move_type.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pos: msg.pos.as_slice().into(),
        move_type: msg.move_type.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pos: msg.pos
          .into_iter()
          .collect(),
      move_type: msg.move_type.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetPosReachable_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosReachable_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for GetPosReachable_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetPosReachable_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetPosReachable_Response {
  type RmwMsg = super::srv::rmw::GetPosReachable_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetDHParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDHParam_Request {
    /// 单位见 RobotDHParam.msg
    pub param: super::msg::RobotDHParam,

}



impl Default for SetDHParam_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetDHParam_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetDHParam_Request {
  type RmwMsg = super::srv::rmw::SetDHParam_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        param: super::msg::RobotDHParam::into_rmw_message(std::borrow::Cow::Owned(msg.param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        param: super::msg::RobotDHParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      param: super::msg::RobotDHParam::from_rmw_message(msg.param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetDHParam_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDHParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetDHParam_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetDHParam_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetDHParam_Response {
  type RmwMsg = super::srv::rmw::SetDHParam_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetDHParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDHParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetDHParam_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetDHParam_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetDHParam_Request {
  type RmwMsg = super::srv::rmw::GetDHParam_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetDHParam_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetDHParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 单位见 RobotDHParam.msg
    pub param: super::msg::RobotDHParam,

}



impl Default for GetDHParam_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetDHParam_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetDHParam_Response {
  type RmwMsg = super::srv::rmw::GetDHParam_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        param: super::msg::RobotDHParam::into_rmw_message(std::borrow::Cow::Owned(msg.param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        param: super::msg::RobotDHParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      param: super::msg::RobotDHParam::from_rmw_message(msg.param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetAllJobFileName_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJobFileName_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetAllJobFileName_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetAllJobFileName_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetAllJobFileName_Request {
  type RmwMsg = super::srv::rmw::GetAllJobFileName_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetAllJobFileName_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetAllJobFileName_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub robots_file: Vec<super::msg::JobFileName>,

}



impl Default for GetAllJobFileName_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetAllJobFileName_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetAllJobFileName_Response {
  type RmwMsg = super::srv::rmw::GetAllJobFileName_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        robots_file: msg.robots_file
          .into_iter()
          .map(|elem| super::msg::JobFileName::into_rmw_message(std::borrow::Cow::Owned(elem)).into_owned())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        robots_file: msg.robots_file
          .iter()
          .map(|elem| super::msg::JobFileName::into_rmw_message(std::borrow::Cow::Borrowed(elem)).into_owned())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      robots_file: msg.robots_file
          .into_iter()
          .map(super::msg::JobFileName::from_rmw_message)
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__JobRun_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobRun_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub job_name: std::string::String,

}



impl Default for JobRun_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::JobRun_Request::default())
  }
}

impl rosidl_runtime_rs::Message for JobRun_Request {
  type RmwMsg = super::srv::rmw::JobRun_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        job_name: msg.job_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        job_name: msg.job_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      job_name: msg.job_name.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__JobRun_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobRun_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for JobRun_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::JobRun_Response::default())
  }
}

impl rosidl_runtime_rs::Message for JobRun_Response {
  type RmwMsg = super::srv::rmw::JobRun_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__JobInsertMove_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobInsertMove_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub line: i32,

    /// 单位见 MoveCommand.msg
    pub cmd: super::msg::MoveCommand,

}



impl Default for JobInsertMove_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::JobInsertMove_Request::default())
  }
}

impl rosidl_runtime_rs::Message for JobInsertMove_Request {
  type RmwMsg = super::srv::rmw::JobInsertMove_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        line: msg.line,
        cmd: super::msg::MoveCommand::into_rmw_message(std::borrow::Cow::Owned(msg.cmd)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      line: msg.line,
        cmd: super::msg::MoveCommand::into_rmw_message(std::borrow::Cow::Borrowed(&msg.cmd)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      line: msg.line,
      cmd: super::msg::MoveCommand::from_rmw_message(msg.cmd),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__JobInsertMove_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct JobInsertMove_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for JobInsertMove_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::JobInsertMove_Response::default())
  }
}

impl rosidl_runtime_rs::Message for JobInsertMove_Response {
  type RmwMsg = super::srv::rmw::JobInsertMove_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetGlobalPos_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGlobalPos_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pos_name: std::string::String,

    /// 14 维点位容器（布局与单位见文件头说明）
    pub pos_info: Vec<f64>,

}



impl Default for SetGlobalPos_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetGlobalPos_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetGlobalPos_Request {
  type RmwMsg = super::srv::rmw::SetGlobalPos_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pos_name: msg.pos_name.as_str().into(),
        pos_info: msg.pos_info.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pos_name: msg.pos_name.as_str().into(),
        pos_info: msg.pos_info.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pos_name: msg.pos_name.to_string(),
      pos_info: msg.pos_info
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetGlobalPos_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetGlobalPos_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetGlobalPos_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetGlobalPos_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetGlobalPos_Response {
  type RmwMsg = super::srv::rmw::SetGlobalPos_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetGlobalPos_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetGlobalPos_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub pos_name: std::string::String,

}



impl Default for GetGlobalPos_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetGlobalPos_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetGlobalPos_Request {
  type RmwMsg = super::srv::rmw::GetGlobalPos_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pos_name: msg.pos_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        pos_name: msg.pos_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      pos_name: msg.pos_name.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetGlobalPos_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetGlobalPos_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 14 维点位容器（布局与单位见文件头说明）
    pub pos: Vec<f64>,

}



impl Default for GetGlobalPos_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetGlobalPos_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetGlobalPos_Response {
  type RmwMsg = super::srv::rmw::GetGlobalPos_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        pos: msg.pos.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        pos: msg.pos.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      pos: msg.pos
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__OpenServoJ_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoJ_Request {
    /// 单位: 度/s（速度约束）
    pub vmax: Vec<f64>,

    /// 单位: 度/s²（加速度约束）
    pub amax: Vec<f64>,

    /// 单位: 度/s³（加加速度约束）
    pub jmax: Vec<f64>,

}



impl Default for OpenServoJ_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::OpenServoJ_Request::default())
  }
}

impl rosidl_runtime_rs::Message for OpenServoJ_Request {
  type RmwMsg = super::srv::rmw::OpenServoJ_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        vmax: msg.vmax.into(),
        amax: msg.amax.into(),
        jmax: msg.jmax.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        vmax: msg.vmax.as_slice().into(),
        amax: msg.amax.as_slice().into(),
        jmax: msg.jmax.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      vmax: msg.vmax
          .into_iter()
          .collect(),
      amax: msg.amax
          .into_iter()
          .collect(),
      jmax: msg.jmax
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__OpenServoJ_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoJ_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for OpenServoJ_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::OpenServoJ_Response::default())
  }
}

impl rosidl_runtime_rs::Message for OpenServoJ_Response {
  type RmwMsg = super::srv::rmw::OpenServoJ_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetCurrentMode_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentMode_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub mode: i32,

}



impl Default for SetCurrentMode_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetCurrentMode_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetCurrentMode_Request {
  type RmwMsg = super::srv::rmw::SetCurrentMode_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        mode: msg.mode,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      mode: msg.mode,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      mode: msg.mode,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetCurrentMode_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentMode_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetCurrentMode_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetCurrentMode_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetCurrentMode_Response {
  type RmwMsg = super::srv::rmw::SetCurrentMode_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentMode_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMode_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentMode_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentMode_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMode_Request {
  type RmwMsg = super::srv::rmw::GetCurrentMode_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentMode_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub message: std::string::String,

}



impl Default for GetCurrentMode_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentMode_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMode_Response {
  type RmwMsg = super::srv::rmw::GetCurrentMode_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        mode: msg.mode,
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      mode: msg.mode,
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      mode: msg.mode,
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__QueueMotionSetStatus_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionSetStatus_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub status: bool,

}



impl Default for QueueMotionSetStatus_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::QueueMotionSetStatus_Request::default())
  }
}

impl rosidl_runtime_rs::Message for QueueMotionSetStatus_Request {
  type RmwMsg = super::srv::rmw::QueueMotionSetStatus_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        status: msg.status,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      status: msg.status,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      status: msg.status,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__QueueMotionSetStatus_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionSetStatus_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for QueueMotionSetStatus_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::QueueMotionSetStatus_Response::default())
  }
}

impl rosidl_runtime_rs::Message for QueueMotionSetStatus_Response {
  type RmwMsg = super::srv::rmw::QueueMotionSetStatus_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__QueueMotionMoveJ_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionMoveJ_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub is_continue: bool,

    /// 单位见 MoveCommand.msg
    pub cmd: super::msg::MoveCommand,

}



impl Default for QueueMotionMoveJ_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::QueueMotionMoveJ_Request::default())
  }
}

impl rosidl_runtime_rs::Message for QueueMotionMoveJ_Request {
  type RmwMsg = super::srv::rmw::QueueMotionMoveJ_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        is_continue: msg.is_continue,
        cmd: super::msg::MoveCommand::into_rmw_message(std::borrow::Cow::Owned(msg.cmd)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      is_continue: msg.is_continue,
        cmd: super::msg::MoveCommand::into_rmw_message(std::borrow::Cow::Borrowed(&msg.cmd)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      is_continue: msg.is_continue,
      cmd: super::msg::MoveCommand::from_rmw_message(msg.cmd),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__QueueMotionMoveJ_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct QueueMotionMoveJ_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for QueueMotionMoveJ_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::QueueMotionMoveJ_Response::default())
  }
}

impl rosidl_runtime_rs::Message for QueueMotionMoveJ_Response {
  type RmwMsg = super::srv::rmw::QueueMotionMoveJ_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetRobotState_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub io_port: Vec<std::string::String>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub optional: Vec<std::string::String>,

}



impl Default for GetRobotState_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetRobotState_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetRobotState_Request {
  type RmwMsg = super::srv::rmw::GetRobotState_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        channel: msg.channel,
        stop: msg.stop,
        mode: msg.mode,
        interval: msg.interval,
        io_state: msg.io_state,
        position: msg.position,
        detail_motion_pos: msg.detail_motion_pos,
        pos_sum: msg.pos_sum,
        io_port: msg.io_port
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        optional: msg.optional
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      channel: msg.channel,
      stop: msg.stop,
      mode: msg.mode,
      interval: msg.interval,
      io_state: msg.io_state,
      position: msg.position,
      detail_motion_pos: msg.detail_motion_pos,
      pos_sum: msg.pos_sum,
        io_port: msg.io_port
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
        optional: msg.optional
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      channel: msg.channel,
      stop: msg.stop,
      mode: msg.mode,
      interval: msg.interval,
      io_state: msg.io_state,
      position: msg.position,
      detail_motion_pos: msg.detail_motion_pos,
      pos_sum: msg.pos_sum,
      io_port: msg.io_port
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
      optional: msg.optional
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetRobotState_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotState_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for GetRobotState_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetRobotState_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetRobotState_Response {
  type RmwMsg = super::srv::rmw::GetRobotState_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetRobotJointParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotJointParam_Request {
    /// 关节编号
    pub id: i32,

}



impl Default for GetRobotJointParam_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetRobotJointParam_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetRobotJointParam_Request {
  type RmwMsg = super::srv::rmw::GetRobotJointParam_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        id: msg.id,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      id: msg.id,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      id: msg.id,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetRobotJointParam_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotJointParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 单位见 RobotJointParam.msg
    pub param: super::msg::RobotJointParam,

}



impl Default for GetRobotJointParam_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetRobotJointParam_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetRobotJointParam_Response {
  type RmwMsg = super::srv::rmw::GetRobotJointParam_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        param: super::msg::RobotJointParam::into_rmw_message(std::borrow::Cow::Owned(msg.param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        param: super::msg::RobotJointParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      param: super::msg::RobotJointParam::from_rmw_message(msg.param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetRobotJointParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetRobotJointParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub id: i32,

    /// 单位见 RobotJointParam.msg
    pub param: super::msg::RobotJointParam,

}



impl Default for SetRobotJointParam_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetRobotJointParam_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetRobotJointParam_Request {
  type RmwMsg = super::srv::rmw::SetRobotJointParam_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        id: msg.id,
        param: super::msg::RobotJointParam::into_rmw_message(std::borrow::Cow::Owned(msg.param)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      id: msg.id,
        param: super::msg::RobotJointParam::into_rmw_message(std::borrow::Cow::Borrowed(&msg.param)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      id: msg.id,
      param: super::msg::RobotJointParam::from_rmw_message(msg.param),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetRobotJointParam_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetRobotJointParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetRobotJointParam_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetRobotJointParam_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetRobotJointParam_Response {
  type RmwMsg = super::srv::rmw::SetRobotJointParam_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetJointTemperature_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointTemperature_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetJointTemperature_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetJointTemperature_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetJointTemperature_Request {
  type RmwMsg = super::srv::rmw::GetJointTemperature_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetJointTemperature_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointTemperature_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub temperatures: Vec<f64>,

}



impl Default for GetJointTemperature_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetJointTemperature_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetJointTemperature_Response {
  type RmwMsg = super::srv::rmw::GetJointTemperature_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        temperatures: msg.temperatures.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        temperatures: msg.temperatures.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      temperatures: msg.temperatures
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetJointVoltage_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointVoltage_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetJointVoltage_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetJointVoltage_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetJointVoltage_Request {
  type RmwMsg = super::srv::rmw::GetJointVoltage_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetJointVoltage_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointVoltage_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub joint_voltage: Vec<f64>,


    // This member is not documented.
    #[allow(missing_docs)]
    pub positioner_voltage: Vec<f64>,

}



impl Default for GetJointVoltage_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetJointVoltage_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetJointVoltage_Response {
  type RmwMsg = super::srv::rmw::GetJointVoltage_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        joint_voltage: msg.joint_voltage.into(),
        positioner_voltage: msg.positioner_voltage.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        joint_voltage: msg.joint_voltage.as_slice().into(),
        positioner_voltage: msg.positioner_voltage.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      joint_voltage: msg.joint_voltage
          .into_iter()
          .collect(),
      positioner_voltage: msg.positioner_voltage
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetMotorCurrent_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMotorCurrent_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetMotorCurrent_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMotorCurrent_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetMotorCurrent_Request {
  type RmwMsg = super::srv::rmw::GetMotorCurrent_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetMotorCurrent_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetMotorCurrent_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub motor_current: Vec<f64>,

}



impl Default for GetMotorCurrent_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetMotorCurrent_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetMotorCurrent_Response {
  type RmwMsg = super::srv::rmw::GetMotorCurrent_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        motor_current: msg.motor_current.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        motor_current: msg.motor_current.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      motor_current: msg.motor_current
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetJointSoftwareVersion_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointSoftwareVersion_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub axis_num: i32,

}



impl Default for GetJointSoftwareVersion_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetJointSoftwareVersion_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetJointSoftwareVersion_Request {
  type RmwMsg = super::srv::rmw::GetJointSoftwareVersion_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        axis_num: msg.axis_num,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      axis_num: msg.axis_num,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      axis_num: msg.axis_num,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetJointSoftwareVersion_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetJointSoftwareVersion_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for GetJointSoftwareVersion_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetJointSoftwareVersion_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetJointSoftwareVersion_Response {
  type RmwMsg = super::srv::rmw::GetJointSoftwareVersion_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__RestoreDefaultDHParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RestoreDefaultDHParam_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub robot_num: i32,

}



impl Default for RestoreDefaultDHParam_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::RestoreDefaultDHParam_Request::default())
  }
}

impl rosidl_runtime_rs::Message for RestoreDefaultDHParam_Request {
  type RmwMsg = super::srv::rmw::RestoreDefaultDHParam_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        robot_num: msg.robot_num,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      robot_num: msg.robot_num,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      robot_num: msg.robot_num,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__RestoreDefaultDHParam_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct RestoreDefaultDHParam_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for RestoreDefaultDHParam_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::RestoreDefaultDHParam_Response::default())
  }
}

impl rosidl_runtime_rs::Message for RestoreDefaultDHParam_Response {
  type RmwMsg = super::srv::rmw::RestoreDefaultDHParam_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__LogDownload_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LogDownload_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub count: i32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub directory_path: std::string::String,

}



impl Default for LogDownload_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::LogDownload_Request::default())
  }
}

impl rosidl_runtime_rs::Message for LogDownload_Request {
  type RmwMsg = super::srv::rmw::LogDownload_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        count: msg.count,
        directory_path: msg.directory_path.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      count: msg.count,
        directory_path: msg.directory_path.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      count: msg.count,
      directory_path: msg.directory_path.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__LogDownload_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct LogDownload_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for LogDownload_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::LogDownload_Response::default())
  }
}

impl rosidl_runtime_rs::Message for LogDownload_Response {
  type RmwMsg = super::srv::rmw::LogDownload_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetPosTransform_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosTransform_Request {
    /// 输入姿态量：欧拉角 单位: rad；四元数/旋转矩阵分量 无量纲
    pub input: Vec<f64>,

}



impl Default for GetPosTransform_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetPosTransform_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetPosTransform_Request {
  type RmwMsg = super::srv::rmw::GetPosTransform_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        input: msg.input.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        input: msg.input.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      input: msg.input
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetPosTransform_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetPosTransform_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 输出姿态量：欧拉角 单位: rad；四元数/旋转矩阵分量 无量纲
    pub output: Vec<f64>,

}



impl Default for GetPosTransform_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetPosTransform_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetPosTransform_Response {
  type RmwMsg = super::srv::rmw::GetPosTransform_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        output: msg.output.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        output: msg.output.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      output: msg.output
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetControllerIP_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetControllerIP_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub name: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub addr: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub gateway: std::string::String,


    // This member is not documented.
    #[allow(missing_docs)]
    pub dns: std::string::String,

}



impl Default for SetControllerIP_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetControllerIP_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetControllerIP_Request {
  type RmwMsg = super::srv::rmw::SetControllerIP_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        addr: msg.addr.as_str().into(),
        gateway: msg.gateway.as_str().into(),
        dns: msg.dns.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        name: msg.name.as_str().into(),
        addr: msg.addr.as_str().into(),
        gateway: msg.gateway.as_str().into(),
        dns: msg.dns.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      name: msg.name.to_string(),
      addr: msg.addr.to_string(),
      gateway: msg.gateway.to_string(),
      dns: msg.dns.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetControllerIP_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetControllerIP_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetControllerIP_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetControllerIP_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetControllerIP_Response {
  type RmwMsg = super::srv::rmw::SetControllerIP_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentMotorTorque_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMotorTorque_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentMotorTorque_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentMotorTorque_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMotorTorque_Request {
  type RmwMsg = super::srv::rmw::GetCurrentMotorTorque_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentMotorTorque_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentMotorTorque_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 单位: %（机器人扭矩，长度 7）
    pub motor_torque: Vec<i32>,

    /// 单位: %（外部轴扭矩，长度 5）
    pub motor_torque_sync: Vec<i32>,

}



impl Default for GetCurrentMotorTorque_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentMotorTorque_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentMotorTorque_Response {
  type RmwMsg = super::srv::rmw::GetCurrentMotorTorque_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        motor_torque: msg.motor_torque.into(),
        motor_torque_sync: msg.motor_torque_sync.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        motor_torque: msg.motor_torque.as_slice().into(),
        motor_torque_sync: msg.motor_torque_sync.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      motor_torque: msg.motor_torque
          .into_iter()
          .collect(),
      motor_torque_sync: msg.motor_torque_sync
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentLineJointSpeed_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetCurrentLineJointSpeed_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentLineJointSpeed_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentLineJointSpeed_Request {
  type RmwMsg = super::srv::rmw::GetCurrentLineJointSpeed_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      structure_needs_at_least_one_member: msg.structure_needs_at_least_one_member,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetCurrentLineJointSpeed_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 单位: mm/s（末端线速度）
    pub line_speed: f64,

    /// 单位: 度/s（关节速度，长度 5）
    pub joint_speed: Vec<f64>,

    /// 单位: 度/s（外部轴速度，长度 5）
    pub joint_speed_sync: Vec<f64>,

}



impl Default for GetCurrentLineJointSpeed_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetCurrentLineJointSpeed_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetCurrentLineJointSpeed_Response {
  type RmwMsg = super::srv::rmw::GetCurrentLineJointSpeed_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        line_speed: msg.line_speed,
        joint_speed: msg.joint_speed.into(),
        joint_speed_sync: msg.joint_speed_sync.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      line_speed: msg.line_speed,
        joint_speed: msg.joint_speed.as_slice().into(),
        joint_speed_sync: msg.joint_speed_sync.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      line_speed: msg.line_speed,
      joint_speed: msg.joint_speed
          .into_iter()
          .collect(),
      joint_speed_sync: msg.joint_speed_sync
          .into_iter()
          .collect(),
    }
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


