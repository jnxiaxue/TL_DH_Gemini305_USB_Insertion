// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetCurrentLineJointSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_current_line_joint_speed__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{


}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>()
{
  return ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetCurrentLineJointSpeed_Response_joint_speed_sync
{
public:
  explicit Init_GetCurrentLineJointSpeed_Response_joint_speed_sync(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response joint_speed_sync(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response::_joint_speed_sync_type arg)
  {
    msg_.joint_speed_sync = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response msg_;
};

class Init_GetCurrentLineJointSpeed_Response_joint_speed
{
public:
  explicit Init_GetCurrentLineJointSpeed_Response_joint_speed(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response & msg)
  : msg_(msg)
  {}
  Init_GetCurrentLineJointSpeed_Response_joint_speed_sync joint_speed(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response::_joint_speed_type arg)
  {
    msg_.joint_speed = std::move(arg);
    return Init_GetCurrentLineJointSpeed_Response_joint_speed_sync(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response msg_;
};

class Init_GetCurrentLineJointSpeed_Response_line_speed
{
public:
  explicit Init_GetCurrentLineJointSpeed_Response_line_speed(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response & msg)
  : msg_(msg)
  {}
  Init_GetCurrentLineJointSpeed_Response_joint_speed line_speed(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response::_line_speed_type arg)
  {
    msg_.line_speed = std::move(arg);
    return Init_GetCurrentLineJointSpeed_Response_joint_speed(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response msg_;
};

class Init_GetCurrentLineJointSpeed_Response_message
{
public:
  explicit Init_GetCurrentLineJointSpeed_Response_message(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response & msg)
  : msg_(msg)
  {}
  Init_GetCurrentLineJointSpeed_Response_line_speed message(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetCurrentLineJointSpeed_Response_line_speed(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response msg_;
};

class Init_GetCurrentLineJointSpeed_Response_success
{
public:
  Init_GetCurrentLineJointSpeed_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetCurrentLineJointSpeed_Response_message success(::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetCurrentLineJointSpeed_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetCurrentLineJointSpeed_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__BUILDER_HPP_
