// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/ToolParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/tool_param__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const ToolParam & msg,
  std::ostream & out)
{
  out << "{";
  // member: x
  {
    out << "x: ";
    rosidl_generator_traits::value_to_yaml(msg.x, out);
    out << ", ";
  }

  // member: y
  {
    out << "y: ";
    rosidl_generator_traits::value_to_yaml(msg.y, out);
    out << ", ";
  }

  // member: z
  {
    out << "z: ";
    rosidl_generator_traits::value_to_yaml(msg.z, out);
    out << ", ";
  }

  // member: a
  {
    out << "a: ";
    rosidl_generator_traits::value_to_yaml(msg.a, out);
    out << ", ";
  }

  // member: b
  {
    out << "b: ";
    rosidl_generator_traits::value_to_yaml(msg.b, out);
    out << ", ";
  }

  // member: c
  {
    out << "c: ";
    rosidl_generator_traits::value_to_yaml(msg.c, out);
    out << ", ";
  }

  // member: payload_mass
  {
    out << "payload_mass: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass, out);
    out << ", ";
  }

  // member: payload_inertia
  {
    out << "payload_inertia: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_inertia, out);
    out << ", ";
  }

  // member: payload_mass_center_x
  {
    out << "payload_mass_center_x: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass_center_x, out);
    out << ", ";
  }

  // member: payload_mass_center_y
  {
    out << "payload_mass_center_y: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass_center_y, out);
    out << ", ";
  }

  // member: payload_mass_center_z
  {
    out << "payload_mass_center_z: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass_center_z, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const ToolParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: x
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "x: ";
    rosidl_generator_traits::value_to_yaml(msg.x, out);
    out << "\n";
  }

  // member: y
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "y: ";
    rosidl_generator_traits::value_to_yaml(msg.y, out);
    out << "\n";
  }

  // member: z
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "z: ";
    rosidl_generator_traits::value_to_yaml(msg.z, out);
    out << "\n";
  }

  // member: a
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "a: ";
    rosidl_generator_traits::value_to_yaml(msg.a, out);
    out << "\n";
  }

  // member: b
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "b: ";
    rosidl_generator_traits::value_to_yaml(msg.b, out);
    out << "\n";
  }

  // member: c
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "c: ";
    rosidl_generator_traits::value_to_yaml(msg.c, out);
    out << "\n";
  }

  // member: payload_mass
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "payload_mass: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass, out);
    out << "\n";
  }

  // member: payload_inertia
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "payload_inertia: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_inertia, out);
    out << "\n";
  }

  // member: payload_mass_center_x
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "payload_mass_center_x: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass_center_x, out);
    out << "\n";
  }

  // member: payload_mass_center_y
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "payload_mass_center_y: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass_center_y, out);
    out << "\n";
  }

  // member: payload_mass_center_z
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "payload_mass_center_z: ";
    rosidl_generator_traits::value_to_yaml(msg.payload_mass_center_z, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const ToolParam & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::ToolParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::ToolParam & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::ToolParam>()
{
  return "tl_ros2_interface::msg::ToolParam";
}

template<>
inline const char * name<tl_ros2_interface::msg::ToolParam>()
{
  return "tl_ros2_interface/msg/ToolParam";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::ToolParam>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::ToolParam>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<tl_ros2_interface::msg::ToolParam>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__TRAITS_HPP_
