// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/LineSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/line_speed__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

// Include directives for member types
// Member 'header'
#include "std_msgs/msg/detail/header__traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const LineSpeed & msg,
  std::ostream & out)
{
  out << "{";
  // member: header
  {
    out << "header: ";
    to_flow_style_yaml(msg.header, out);
    out << ", ";
  }

  // member: line_speed
  {
    out << "line_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.line_speed, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const LineSpeed & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: header
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "header:\n";
    to_block_style_yaml(msg.header, out, indentation + 2);
  }

  // member: line_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "line_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.line_speed, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const LineSpeed & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace msg

}  // namespace tl_ros2_interface

namespace rosidl_generator_traits
{

[[deprecated("use tl_ros2_interface::msg::to_block_style_yaml() instead")]]
inline void to_yaml(
  const tl_ros2_interface::msg::LineSpeed & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::LineSpeed & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::LineSpeed>()
{
  return "tl_ros2_interface::msg::LineSpeed";
}

template<>
inline const char * name<tl_ros2_interface::msg::LineSpeed>()
{
  return "tl_ros2_interface/msg/LineSpeed";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::LineSpeed>
  : std::integral_constant<bool, has_fixed_size<std_msgs::msg::Header>::value> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::LineSpeed>
  : std::integral_constant<bool, has_bounded_size<std_msgs::msg::Header>::value> {};

template<>
struct is_message<tl_ros2_interface::msg::LineSpeed>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__TRAITS_HPP_
