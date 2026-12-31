// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/JobFileName.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/job_file_name__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const JobFileName & msg,
  std::ostream & out)
{
  out << "{";
  // member: file_name
  {
    if (msg.file_name.size() == 0) {
      out << "file_name: []";
    } else {
      out << "file_name: [";
      size_t pending_items = msg.file_name.size();
      for (auto item : msg.file_name) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const JobFileName & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: file_name
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.file_name.size() == 0) {
      out << "file_name: []\n";
    } else {
      out << "file_name:\n";
      for (auto item : msg.file_name) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const JobFileName & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::JobFileName & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::JobFileName & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::JobFileName>()
{
  return "tl_ros2_interface::msg::JobFileName";
}

template<>
inline const char * name<tl_ros2_interface::msg::JobFileName>()
{
  return "tl_ros2_interface/msg/JobFileName";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::JobFileName>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::JobFileName>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::JobFileName>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__TRAITS_HPP_
