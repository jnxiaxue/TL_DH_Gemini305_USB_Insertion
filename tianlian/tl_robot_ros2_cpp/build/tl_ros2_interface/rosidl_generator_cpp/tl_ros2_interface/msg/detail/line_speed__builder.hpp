// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/LineSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/line_speed__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_LineSpeed_line_speed
{
public:
  explicit Init_LineSpeed_line_speed(::tl_ros2_interface::msg::LineSpeed & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::LineSpeed line_speed(::tl_ros2_interface::msg::LineSpeed::_line_speed_type arg)
  {
    msg_.line_speed = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::LineSpeed msg_;
};

class Init_LineSpeed_header
{
public:
  Init_LineSpeed_header()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_LineSpeed_line_speed header(::tl_ros2_interface::msg::LineSpeed::_header_type arg)
  {
    msg_.header = std::move(arg);
    return Init_LineSpeed_line_speed(msg_);
  }

private:
  ::tl_ros2_interface::msg::LineSpeed msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::LineSpeed>()
{
  return tl_ros2_interface::msg::builder::Init_LineSpeed_header();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__BUILDER_HPP_
