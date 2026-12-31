#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to tl_ros2_interface__srv__SetSpeed_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetSpeed_Request {
    /// 全局运行速度，单位：%（0<speed≤100）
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

    /// 全局运行速度，单位：%（0<speed≤100）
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


// Corresponds to tl_ros2_interface__srv__GetArmStatus_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetArmStatus_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetArmStatus_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetArmStatus_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetArmStatus_Request {
  type RmwMsg = super::srv::rmw::GetArmStatus_Request;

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


// Corresponds to tl_ros2_interface__srv__GetArmStatus_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetArmStatus_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// "STOP" / "PAUSE" / "RUNNING" / "UNKNOWN"；查询失败时 success=false 且 run_state="UNKNOWN"
    pub run_state: std::string::String,

}



impl Default for GetArmStatus_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetArmStatus_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetArmStatus_Response {
  type RmwMsg = super::srv::rmw::GetArmStatus_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        run_state: msg.run_state.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        run_state: msg.run_state.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      run_state: msg.run_state.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__Fk_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Fk_Request {
    /// 输出位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
    pub frame: i32,

    /// 关节角，6 或 7 元素（不少于本体轴数，rad；6 轴第 7 位为外部轴，本地模型忽略）
    pub joints: Vec<f64>,

}



impl Default for Fk_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::Fk_Request::default())
  }
}

impl rosidl_runtime_rs::Message for Fk_Request {
  type RmwMsg = super::srv::rmw::Fk_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        frame: msg.frame,
        joints: msg.joints.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      frame: msg.frame,
        joints: msg.joints.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      frame: msg.frame,
      joints: msg.joints
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__Fk_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Fk_Response {
    /// 0=OK；-1=参数/模型非法；-2=未连接
    pub status: i32,

    /// 成功/失败描述
    pub message: std::string::String,

    /// TCP 位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，6 轴为 0，7 轴 ψ 无定义时为 NaN）
    pub pose: super::msg::CartesianPose,

}



impl Default for Fk_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::Fk_Response::default())
  }
}

impl rosidl_runtime_rs::Message for Fk_Response {
  type RmwMsg = super::srv::rmw::Fk_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        status: msg.status,
        message: msg.message.as_str().into(),
        pose: super::msg::CartesianPose::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      status: msg.status,
        message: msg.message.as_str().into(),
        pose: super::msg::CartesianPose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      status: msg.status,
      message: msg.message.to_string(),
      pose: super::msg::CartesianPose::from_rmw_message(msg.pose),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__Ik_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Ik_Request {
    /// 输入位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
    pub frame: i32,

    /// 目标位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，7 轴硬约束，6 轴忽略）
    pub pose: super::msg::CartesianPose,

    /// 形态（0=默认/自动；1~8 指定分支）
    pub form: i32,

    /// 逆解参考关节角（rad，必填；6 或 7 元素，不少于本体轴数）
    pub reference_pos: Vec<f64>,

}



impl Default for Ik_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::Ik_Request::default())
  }
}

impl rosidl_runtime_rs::Message for Ik_Request {
  type RmwMsg = super::srv::rmw::Ik_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        frame: msg.frame,
        pose: super::msg::CartesianPose::into_rmw_message(std::borrow::Cow::Owned(msg.pose)).into_owned(),
        form: msg.form,
        reference_pos: msg.reference_pos.into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      frame: msg.frame,
        pose: super::msg::CartesianPose::into_rmw_message(std::borrow::Cow::Borrowed(&msg.pose)).into_owned(),
      form: msg.form,
        reference_pos: msg.reference_pos.as_slice().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      frame: msg.frame,
      pose: super::msg::CartesianPose::from_rmw_message(msg.pose),
      form: msg.form,
      reference_pos: msg.reference_pos
          .into_iter()
          .collect(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__Ik_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct Ik_Response {
    /// 求解状态：0=OK 1=SINGULAR_WRIST 2=SINGULAR_ELBOW 3=SINGULAR_SHOULDER 4=SINGULAR_ARM_ANGLE 5=BRANCH_SWITCHED（0~5 均成功）；6=UNREACHABLE 7=NO_SOLUTION 8=LIMIT_EXCEEDED 9=NOT_CONVERGED；-1=参数/模型非法 -2=未连接
    pub status: i32,

    /// 状态描述（含失败原因）
    pub message: std::string::String,

    /// 解算关节角（rad，定长 7；失败时为 NaN；6 轴第 7 位为 0）
    pub joints: [f64; 7],

}



impl Default for Ik_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::Ik_Response::default())
  }
}

impl rosidl_runtime_rs::Message for Ik_Response {
  type RmwMsg = super::srv::rmw::Ik_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        status: msg.status,
        message: msg.message.as_str().into(),
        joints: msg.joints,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      status: msg.status,
        message: msg.message.as_str().into(),
        joints: msg.joints,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      status: msg.status,
      message: msg.message.to_string(),
      joints: msg.joints,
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
    /// 关节轴序号
    pub axis: i32,

    /// true=正方向，false=负方向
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
    /// 拖拽方式：0=无（关闭）1=力矩模式 2=位置模式；其余值返回失败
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


// Corresponds to tl_ros2_interface__srv__SetTeachType_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetTeachType_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub type_: i32,

}



impl Default for SetTeachType_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetTeachType_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SetTeachType_Request {
  type RmwMsg = super::srv::rmw::SetTeachType_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      type_: msg.type_,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      type_: msg.type_,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__SetTeachType_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetTeachType_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for SetTeachType_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SetTeachType_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SetTeachType_Response {
  type RmwMsg = super::srv::rmw::SetTeachType_Response;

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


// Corresponds to tl_ros2_interface__srv__GetTeachType_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetTeachType_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for GetTeachType_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetTeachType_Request::default())
  }
}

impl rosidl_runtime_rs::Message for GetTeachType_Request {
  type RmwMsg = super::srv::rmw::GetTeachType_Request;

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


// Corresponds to tl_ros2_interface__srv__GetTeachType_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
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
    pub message: std::string::String,

}



impl Default for GetTeachType_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::GetTeachType_Response::default())
  }
}

impl rosidl_runtime_rs::Message for GetTeachType_Response {
  type RmwMsg = super::srv::rmw::GetTeachType_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        type_: msg.type_,
        success: msg.success,
        message: msg.message.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      type_: msg.type_,
      success: msg.success,
        message: msg.message.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      type_: msg.type_,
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
    /// 轨迹名称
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


// Corresponds to tl_ros2_interface__srv__DragTrajectoryPlayback_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryPlayback_Request {
    /// 控制器内轨迹文件名，如 "traj_test.txt"
    pub trajectory_name: std::string::String,

    /// 回放速度百分比，范围 [1, 100]
    pub velocity: i32,

}



impl Default for DragTrajectoryPlayback_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DragTrajectoryPlayback_Request::default())
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryPlayback_Request {
  type RmwMsg = super::srv::rmw::DragTrajectoryPlayback_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        trajectory_name: msg.trajectory_name.as_str().into(),
        velocity: msg.velocity,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        trajectory_name: msg.trajectory_name.as_str().into(),
      velocity: msg.velocity,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      trajectory_name: msg.trajectory_name.to_string(),
      velocity: msg.velocity,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__DragTrajectoryPlayback_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryPlayback_Response {
    /// true = 指令已被控制器接受（不代表回放结束）
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for DragTrajectoryPlayback_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DragTrajectoryPlayback_Response::default())
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryPlayback_Response {
  type RmwMsg = super::srv::rmw::DragTrajectoryPlayback_Response;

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


// Corresponds to tl_ros2_interface__srv__DragTrajectoryDelete_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryDelete_Request {
    /// 控制器内轨迹文件名，如 "traj_test.txt"
    pub trajectory_name: std::string::String,

}



impl Default for DragTrajectoryDelete_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DragTrajectoryDelete_Request::default())
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryDelete_Request {
  type RmwMsg = super::srv::rmw::DragTrajectoryDelete_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        trajectory_name: msg.trajectory_name.as_str().into(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        trajectory_name: msg.trajectory_name.as_str().into(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      trajectory_name: msg.trajectory_name.to_string(),
    }
  }
}


// Corresponds to tl_ros2_interface__srv__DragTrajectoryDelete_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryDelete_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for DragTrajectoryDelete_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DragTrajectoryDelete_Response::default())
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryDelete_Response {
  type RmwMsg = super::srv::rmw::DragTrajectoryDelete_Response;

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


// Corresponds to tl_ros2_interface__srv__DragTrajectoryList_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryList_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub structure_needs_at_least_one_member: u8,

}



impl Default for DragTrajectoryList_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DragTrajectoryList_Request::default())
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryList_Request {
  type RmwMsg = super::srv::rmw::DragTrajectoryList_Request;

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


// Corresponds to tl_ros2_interface__srv__DragTrajectoryList_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct DragTrajectoryList_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

    /// 轨迹文件名列表；查询成功但控制器无轨迹时为空数组
    pub trajectory_files: Vec<std::string::String>,

}



impl Default for DragTrajectoryList_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::DragTrajectoryList_Response::default())
  }
}

impl rosidl_runtime_rs::Message for DragTrajectoryList_Response {
  type RmwMsg = super::srv::rmw::DragTrajectoryList_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        success: msg.success,
        message: msg.message.as_str().into(),
        trajectory_files: msg.trajectory_files
          .into_iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
        trajectory_files: msg.trajectory_files
          .iter()
          .map(|elem| elem.as_str().into())
          .collect(),
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      trajectory_files: msg.trajectory_files
          .into_iter()
          .map(|elem| elem.to_string())
          .collect(),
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
    /// 工具手编号
    pub tool_num: i32,

    /// 工具参数（位置 m、旋转 rad、质量 kg，见 ToolParam.msg）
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
    /// 用户坐标系编号（1~N）
    pub user_num: i32,

    /// 用户坐标（position m + rpy rad）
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


// Corresponds to tl_ros2_interface__srv__SetCurrentCoord_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetCurrentCoord_Request {
    /// 坐标系：0=关节 1=基坐标 2=工具 3=用户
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

    /// 当前坐标系：0=关节 1=基坐标 2=工具 3=用户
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
    /// 工具坐标系编号
    pub tool_num: i32,

    /// 用户坐标系编号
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

    /// 当前工具坐标系编号
    pub tool_num: i32,

    /// 当前用户坐标系编号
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


// Corresponds to tl_ros2_interface__srv__SetDigitalOutput_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetDigitalOutput_Request {
    /// 输出端口号
    pub port: i32,

    /// 输出值：0=低，1=高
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

    /// 数字输入状态（0=低，1=高）
    pub input: Vec<i32>,

    /// 数字输出状态（0=低，1=高）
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
    /// 主站编号
    pub master_id: i32,

    /// 寄存器起始地址
    pub addr: i32,

    /// 要写入的寄存器值
    pub data: Vec<i32>,

    /// 主站参数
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
    /// 主站编号
    pub master_id: i32,

    /// 寄存器起始地址
    pub addr: i32,

    /// 读取寄存器数量
    pub quantity: i32,

    /// 主站参数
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

    /// 读到的寄存器值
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
    /// 源坐标系：0=关节 1=基坐标 2=工具 3=用户
    pub origin_coord: i32,

    /// 目标坐标系：0=关节 1=基坐标 2=工具 3=用户
    pub target_coord: i32,

    /// 形态
    pub form: i32,

    /// 源坐标（关节：rad；直角/工具/用户：m + rad）
    pub origin_pos: Vec<f64>,

    /// 逆解参考关节角（rad）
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

    /// 转换结果（关节：rad；直角/工具/用户：m + rad）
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
    /// 长度 14，布局同全局点位：[0]坐标系 [1]单位制 [2]形态 [3]工具 [4]用户 [5][6]备用 [7-13]点位（位置 mm、角度按 [1]）
    pub pos: Vec<f64>,

    /// 运动类型："MOVJ" 或 "MOVL"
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
    /// 查询本身是否成功（与可达性解耦）
    pub success: bool,

    /// 成功/失败描述
    pub message: std::string::String,

    /// success=true 时有效：true=可达，false=不可达
    pub reachable: bool,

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
        reachable: msg.reachable,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      success: msg.success,
        message: msg.message.as_str().into(),
      reachable: msg.reachable,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      success: msg.success,
      message: msg.message.to_string(),
      reachable: msg.reachable,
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

    /// DH 参数（单位见 RobotDHParam.msg）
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


// Corresponds to tl_ros2_interface__srv__OpenServoJ_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoJ_Request {
    /// 各轴最大速度，固定 7 元素，单位：rad/s
    pub vmax: Vec<f64>,

    /// 各轴最大加速度，固定 7 元素，单位：rad/s²
    pub amax: Vec<f64>,

    /// 各轴最大加加速度，固定 7 元素，单位：rad/s³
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


// Corresponds to tl_ros2_interface__srv__OpenServoCst_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoCst_Request {
    /// false（默认值）= 开启重力补偿；true = 关闭
    pub disable_gravity_compensation: bool,

}



impl Default for OpenServoCst_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::OpenServoCst_Request::default())
  }
}

impl rosidl_runtime_rs::Message for OpenServoCst_Request {
  type RmwMsg = super::srv::rmw::OpenServoCst_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        disable_gravity_compensation: msg.disable_gravity_compensation,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      disable_gravity_compensation: msg.disable_gravity_compensation,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      disable_gravity_compensation: msg.disable_gravity_compensation,
    }
  }
}


// Corresponds to tl_ros2_interface__srv__OpenServoCst_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct OpenServoCst_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub success: bool,


    // This member is not documented.
    #[allow(missing_docs)]
    pub message: std::string::String,

}



impl Default for OpenServoCst_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::OpenServoCst_Response::default())
  }
}

impl rosidl_runtime_rs::Message for OpenServoCst_Response {
  type RmwMsg = super::srv::rmw::OpenServoCst_Response;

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
    /// 模式：0=示教 1=远程 2=运行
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
    /// 当前模式：0=示教 1=远程 2=运行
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
    /// true=打开队列模式，false=关闭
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
    /// false=新队列立即执行；true=继续排队不运动
    pub is_continue: bool,

    /// 运动指令（单位与布局见 MoveCommand.msg，velocity 同 MOVJ 口径 %）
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


// Corresponds to tl_ros2_interface__srv__GetRobotJointParam_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct GetRobotJointParam_Request {
    /// 关节轴序号（从 1 开始）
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

    /// 关节参数（单位见 RobotJointParam.msg）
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


// Corresponds to tl_ros2_interface__srv__SetControllerIP_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SetControllerIP_Request {
    /// 网口名称（如 "eth0"）
    pub name: std::string::String,

    /// IP 地址
    pub addr: std::string::String,

    /// 网关地址
    pub gateway: std::string::String,

    /// DNS 地址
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


