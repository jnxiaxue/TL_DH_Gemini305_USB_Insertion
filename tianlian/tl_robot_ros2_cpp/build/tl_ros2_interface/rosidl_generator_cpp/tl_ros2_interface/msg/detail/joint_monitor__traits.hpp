// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/joint_monitor__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

// Include directives for member types
// Member 'header'
#include "std_msgs/msg/detail/header__traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const JointMonitor & msg,
  std::ostream & out)
{
  out << "{";
  // member: header
  {
    out << "header: ";
    to_flow_style_yaml(msg.header, out);
    out << ", ";
  }

  // member: motor_current
  {
    if (msg.motor_current.size() == 0) {
      out << "motor_current: []";
    } else {
      out << "motor_current: [";
      size_t pending_items = msg.motor_current.size();
      for (auto item : msg.motor_current) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: temperature
  {
    if (msg.temperature.size() == 0) {
      out << "temperature: []";
    } else {
      out << "temperature: [";
      size_t pending_items = msg.temperature.size();
      for (auto item : msg.temperature) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: joint_voltage
  {
    if (msg.joint_voltage.size() == 0) {
      out << "joint_voltage: []";
    } else {
      out << "joint_voltage: [";
      size_t pending_items = msg.joint_voltage.size();
      for (auto item : msg.joint_voltage) {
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
  const JointMonitor & msg,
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

  // member: motor_current
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.motor_current.size() == 0) {
      out << "motor_current: []\n";
    } else {
      out << "motor_current:\n";
      for (auto item : msg.motor_current) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: temperature
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.temperature.size() == 0) {
      out << "temperature: []\n";
    } else {
      out << "temperature:\n";
      for (auto item : msg.temperature) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: joint_voltage
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.joint_voltage.size() == 0) {
      out << "joint_voltage: []\n";
    } else {
      out << "joint_voltage:\n";
      for (auto item : msg.joint_voltage) {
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

inline std::string to_yaml(const JointMonitor & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::JointMonitor & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::JointMonitor & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::JointMonitor>()
{
  return "tl_ros2_interface::msg::JointMonitor";
}

template<>
inline const char * name<tl_ros2_interface::msg::JointMonitor>()
{
  return "tl_ros2_interface/msg/JointMonitor";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::JointMonitor>
  : std::integral_constant<bool, has_fixed_size<std_msgs::msg::Header>::value> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::JointMonitor>
  : std::integral_constant<bool, has_bounded_size<std_msgs::msg::Header>::value> {};

template<>
struct is_message<tl_ros2_interface::msg::JointMonitor>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__TRAITS_HPP_
