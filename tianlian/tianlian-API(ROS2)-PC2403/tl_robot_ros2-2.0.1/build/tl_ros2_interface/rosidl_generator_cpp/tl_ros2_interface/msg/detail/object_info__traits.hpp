// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/ObjectInfo.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/object_info__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

// Include directives for member types
// Member 'pos'
#include "geometry_msgs/msg/detail/point_stamped__traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const ObjectInfo & msg,
  std::ostream & out)
{
  out << "{";
  // member: type
  {
    out << "type: ";
    rosidl_generator_traits::value_to_yaml(msg.type, out);
    out << ", ";
  }

  // member: pos
  {
    out << "pos: ";
    to_flow_style_yaml(msg.pos, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const ObjectInfo & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: type
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "type: ";
    rosidl_generator_traits::value_to_yaml(msg.type, out);
    out << "\n";
  }

  // member: pos
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "pos:\n";
    to_block_style_yaml(msg.pos, out, indentation + 2);
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const ObjectInfo & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::ObjectInfo & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::ObjectInfo & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::ObjectInfo>()
{
  return "tl_ros2_interface::msg::ObjectInfo";
}

template<>
inline const char * name<tl_ros2_interface::msg::ObjectInfo>()
{
  return "tl_ros2_interface/msg/ObjectInfo";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::ObjectInfo>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::ObjectInfo>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::ObjectInfo>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__TRAITS_HPP_
