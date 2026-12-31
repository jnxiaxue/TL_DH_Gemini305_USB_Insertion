// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/SetDigitalOutput.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_DIGITAL_OUTPUT__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_DIGITAL_OUTPUT__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/set_digital_output__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetDigitalOutput_Request_value
{
public:
  explicit Init_SetDigitalOutput_Request_value(::tl_ros2_interface::srv::SetDigitalOutput_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetDigitalOutput_Request value(::tl_ros2_interface::srv::SetDigitalOutput_Request::_value_type arg)
  {
    msg_.value = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetDigitalOutput_Request msg_;
};

class Init_SetDigitalOutput_Request_port
{
public:
  Init_SetDigitalOutput_Request_port()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetDigitalOutput_Request_value port(::tl_ros2_interface::srv::SetDigitalOutput_Request::_port_type arg)
  {
    msg_.port = std::move(arg);
    return Init_SetDigitalOutput_Request_value(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetDigitalOutput_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetDigitalOutput_Request>()
{
  return tl_ros2_interface::srv::builder::Init_SetDigitalOutput_Request_port();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetDigitalOutput_Response_message
{
public:
  explicit Init_SetDigitalOutput_Response_message(::tl_ros2_interface::srv::SetDigitalOutput_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetDigitalOutput_Response message(::tl_ros2_interface::srv::SetDigitalOutput_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetDigitalOutput_Response msg_;
};

class Init_SetDigitalOutput_Response_success
{
public:
  Init_SetDigitalOutput_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetDigitalOutput_Response_message success(::tl_ros2_interface::srv::SetDigitalOutput_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_SetDigitalOutput_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetDigitalOutput_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetDigitalOutput_Response>()
{
  return tl_ros2_interface::srv::builder::Init_SetDigitalOutput_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_DIGITAL_OUTPUT__BUILDER_HPP_
