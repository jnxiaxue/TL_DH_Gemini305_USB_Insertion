// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetDigitalInputOutput.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_DIGITAL_INPUT_OUTPUT__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_DIGITAL_INPUT_OUTPUT__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_digital_input_output__struct.hpp"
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
auto build<::tl_ros2_interface::srv::GetDigitalInputOutput_Request>()
{
  return ::tl_ros2_interface::srv::GetDigitalInputOutput_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetDigitalInputOutput_Response_output
{
public:
  explicit Init_GetDigitalInputOutput_Response_output(::tl_ros2_interface::srv::GetDigitalInputOutput_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetDigitalInputOutput_Response output(::tl_ros2_interface::srv::GetDigitalInputOutput_Response::_output_type arg)
  {
    msg_.output = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDigitalInputOutput_Response msg_;
};

class Init_GetDigitalInputOutput_Response_input
{
public:
  explicit Init_GetDigitalInputOutput_Response_input(::tl_ros2_interface::srv::GetDigitalInputOutput_Response & msg)
  : msg_(msg)
  {}
  Init_GetDigitalInputOutput_Response_output input(::tl_ros2_interface::srv::GetDigitalInputOutput_Response::_input_type arg)
  {
    msg_.input = std::move(arg);
    return Init_GetDigitalInputOutput_Response_output(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDigitalInputOutput_Response msg_;
};

class Init_GetDigitalInputOutput_Response_message
{
public:
  explicit Init_GetDigitalInputOutput_Response_message(::tl_ros2_interface::srv::GetDigitalInputOutput_Response & msg)
  : msg_(msg)
  {}
  Init_GetDigitalInputOutput_Response_input message(::tl_ros2_interface::srv::GetDigitalInputOutput_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetDigitalInputOutput_Response_input(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDigitalInputOutput_Response msg_;
};

class Init_GetDigitalInputOutput_Response_success
{
public:
  Init_GetDigitalInputOutput_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetDigitalInputOutput_Response_message success(::tl_ros2_interface::srv::GetDigitalInputOutput_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetDigitalInputOutput_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDigitalInputOutput_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetDigitalInputOutput_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetDigitalInputOutput_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_DIGITAL_INPUT_OUTPUT__BUILDER_HPP_
