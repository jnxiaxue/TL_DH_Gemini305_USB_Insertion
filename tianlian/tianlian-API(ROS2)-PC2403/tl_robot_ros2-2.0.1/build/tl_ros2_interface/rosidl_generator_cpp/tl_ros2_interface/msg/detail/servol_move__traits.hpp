// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/ServolMove.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/servol_move__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const ServolMove & msg,
  std::ostream & out)
{
  out << "{";
  // member: target_pose
  {
    if (msg.target_pose.size() == 0) {
      out << "target_pose: []";
    } else {
      out << "target_pose: [";
      size_t pending_items = msg.target_pose.size();
      for (auto item : msg.target_pose) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: step_size
  {
    out << "step_size: ";
    rosidl_generator_traits::value_to_yaml(msg.step_size, out);
    out << ", ";
  }

  // member: coord
  {
    out << "coord: ";
    rosidl_generator_traits::value_to_yaml(msg.coord, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const ServolMove & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: target_pose
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.target_pose.size() == 0) {
      out << "target_pose: []\n";
    } else {
      out << "target_pose:\n";
      for (auto item : msg.target_pose) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: step_size
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "step_size: ";
    rosidl_generator_traits::value_to_yaml(msg.step_size, out);
    out << "\n";
  }

  // member: coord
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "coord: ";
    rosidl_generator_traits::value_to_yaml(msg.coord, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const ServolMove & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::ServolMove & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::ServolMove & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::ServolMove>()
{
  return "tl_ros2_interface::msg::ServolMove";
}

template<>
inline const char * name<tl_ros2_interface::msg::ServolMove>()
{
  return "tl_ros2_interface/msg/ServolMove";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::ServolMove>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::ServolMove>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::ServolMove>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__TRAITS_HPP_
