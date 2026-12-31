// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/Ik.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__IK__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__IK__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/ik__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_Ik_Request_reference_pos
{
public:
  explicit Init_Ik_Request_reference_pos(::tl_ros2_interface::srv::Ik_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::Ik_Request reference_pos(::tl_ros2_interface::srv::Ik_Request::_reference_pos_type arg)
  {
    msg_.reference_pos = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Request msg_;
};

class Init_Ik_Request_form
{
public:
  explicit Init_Ik_Request_form(::tl_ros2_interface::srv::Ik_Request & msg)
  : msg_(msg)
  {}
  Init_Ik_Request_reference_pos form(::tl_ros2_interface::srv::Ik_Request::_form_type arg)
  {
    msg_.form = std::move(arg);
    return Init_Ik_Request_reference_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Request msg_;
};

class Init_Ik_Request_pose
{
public:
  explicit Init_Ik_Request_pose(::tl_ros2_interface::srv::Ik_Request & msg)
  : msg_(msg)
  {}
  Init_Ik_Request_form pose(::tl_ros2_interface::srv::Ik_Request::_pose_type arg)
  {
    msg_.pose = std::move(arg);
    return Init_Ik_Request_form(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Request msg_;
};

class Init_Ik_Request_frame
{
public:
  Init_Ik_Request_frame()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_Ik_Request_pose frame(::tl_ros2_interface::srv::Ik_Request::_frame_type arg)
  {
    msg_.frame = std::move(arg);
    return Init_Ik_Request_pose(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::Ik_Request>()
{
  return tl_ros2_interface::srv::builder::Init_Ik_Request_frame();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_Ik_Response_joints
{
public:
  explicit Init_Ik_Response_joints(::tl_ros2_interface::srv::Ik_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::Ik_Response joints(::tl_ros2_interface::srv::Ik_Response::_joints_type arg)
  {
    msg_.joints = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Response msg_;
};

class Init_Ik_Response_message
{
public:
  explicit Init_Ik_Response_message(::tl_ros2_interface::srv::Ik_Response & msg)
  : msg_(msg)
  {}
  Init_Ik_Response_joints message(::tl_ros2_interface::srv::Ik_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_Ik_Response_joints(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Response msg_;
};

class Init_Ik_Response_status
{
public:
  Init_Ik_Response_status()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_Ik_Response_message status(::tl_ros2_interface::srv::Ik_Response::_status_type arg)
  {
    msg_.status = std::move(arg);
    return Init_Ik_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::Ik_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::Ik_Response>()
{
  return tl_ros2_interface::srv::builder::Init_Ik_Response_status();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__IK__BUILDER_HPP_
