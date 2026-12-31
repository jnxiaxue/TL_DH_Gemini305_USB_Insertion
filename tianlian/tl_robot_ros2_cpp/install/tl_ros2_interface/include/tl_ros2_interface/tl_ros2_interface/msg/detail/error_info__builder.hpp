// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ErrorInfo.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/error_info__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ErrorInfo_message
{
public:
  explicit Init_ErrorInfo_message(::tl_ros2_interface::msg::ErrorInfo & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ErrorInfo message(::tl_ros2_interface::msg::ErrorInfo::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ErrorInfo msg_;
};

class Init_ErrorInfo_message_code
{
public:
  explicit Init_ErrorInfo_message_code(::tl_ros2_interface::msg::ErrorInfo & msg)
  : msg_(msg)
  {}
  Init_ErrorInfo_message message_code(::tl_ros2_interface::msg::ErrorInfo::_message_code_type arg)
  {
    msg_.message_code = std::move(arg);
    return Init_ErrorInfo_message(msg_);
  }

private:
  ::tl_ros2_interface::msg::ErrorInfo msg_;
};

class Init_ErrorInfo_message_type
{
public:
  explicit Init_ErrorInfo_message_type(::tl_ros2_interface::msg::ErrorInfo & msg)
  : msg_(msg)
  {}
  Init_ErrorInfo_message_code message_type(::tl_ros2_interface::msg::ErrorInfo::_message_type_type arg)
  {
    msg_.message_type = std::move(arg);
    return Init_ErrorInfo_message_code(msg_);
  }

private:
  ::tl_ros2_interface::msg::ErrorInfo msg_;
};

class Init_ErrorInfo_header
{
public:
  Init_ErrorInfo_header()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ErrorInfo_message_type header(::tl_ros2_interface::msg::ErrorInfo::_header_type arg)
  {
    msg_.header = std::move(arg);
    return Init_ErrorInfo_message_type(msg_);
  }

private:
  ::tl_ros2_interface::msg::ErrorInfo msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ErrorInfo>()
{
  return tl_ros2_interface::msg::builder::Init_ErrorInfo_header();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__BUILDER_HPP_
