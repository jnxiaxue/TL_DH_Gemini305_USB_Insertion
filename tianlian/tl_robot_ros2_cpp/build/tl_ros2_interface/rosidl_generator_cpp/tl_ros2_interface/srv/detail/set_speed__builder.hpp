// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/SetSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_SPEED__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_SPEED__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/set_speed__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetSpeed_Request_speed
{
public:
  Init_SetSpeed_Request_speed()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::SetSpeed_Request speed(::tl_ros2_interface::srv::SetSpeed_Request::_speed_type arg)
  {
    msg_.speed = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetSpeed_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetSpeed_Request>()
{
  return tl_ros2_interface::srv::builder::Init_SetSpeed_Request_speed();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetSpeed_Response_message
{
public:
  explicit Init_SetSpeed_Response_message(::tl_ros2_interface::srv::SetSpeed_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetSpeed_Response message(::tl_ros2_interface::srv::SetSpeed_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetSpeed_Response msg_;
};

class Init_SetSpeed_Response_success
{
public:
  Init_SetSpeed_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetSpeed_Response_message success(::tl_ros2_interface::srv::SetSpeed_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_SetSpeed_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetSpeed_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetSpeed_Response>()
{
  return tl_ros2_interface::srv::builder::Init_SetSpeed_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_SPEED__BUILDER_HPP_
