// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/robot_joint_param__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const RobotJointParam & msg,
  std::ostream & out)
{
  out << "{";
  // member: reduction_ratio
  {
    out << "reduction_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.reduction_ratio, out);
    out << ", ";
  }

  // member: encoder_resolution
  {
    out << "encoder_resolution: ";
    rosidl_generator_traits::value_to_yaml(msg.encoder_resolution, out);
    out << ", ";
  }

  // member: pos_sw_limit
  {
    out << "pos_sw_limit: ";
    rosidl_generator_traits::value_to_yaml(msg.pos_sw_limit, out);
    out << ", ";
  }

  // member: neg_sw_limit
  {
    out << "neg_sw_limit: ";
    rosidl_generator_traits::value_to_yaml(msg.neg_sw_limit, out);
    out << ", ";
  }

  // member: rated_rot_speed
  {
    out << "rated_rot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_rot_speed, out);
    out << ", ";
  }

  // member: rated_derot_speed
  {
    out << "rated_derot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_derot_speed, out);
    out << ", ";
  }

  // member: max_rot_speed
  {
    out << "max_rot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.max_rot_speed, out);
    out << ", ";
  }

  // member: max_derot_speed
  {
    out << "max_derot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.max_derot_speed, out);
    out << ", ";
  }

  // member: rated_vel
  {
    out << "rated_vel: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_vel, out);
    out << ", ";
  }

  // member: rated_devel
  {
    out << "rated_devel: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_devel, out);
    out << ", ";
  }

  // member: max_acc
  {
    out << "max_acc: ";
    rosidl_generator_traits::value_to_yaml(msg.max_acc, out);
    out << ", ";
  }

  // member: max_dec
  {
    out << "max_dec: ";
    rosidl_generator_traits::value_to_yaml(msg.max_dec, out);
    out << ", ";
  }

  // member: direction
  {
    out << "direction: ";
    rosidl_generator_traits::value_to_yaml(msg.direction, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const RobotJointParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: reduction_ratio
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "reduction_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.reduction_ratio, out);
    out << "\n";
  }

  // member: encoder_resolution
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "encoder_resolution: ";
    rosidl_generator_traits::value_to_yaml(msg.encoder_resolution, out);
    out << "\n";
  }

  // member: pos_sw_limit
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "pos_sw_limit: ";
    rosidl_generator_traits::value_to_yaml(msg.pos_sw_limit, out);
    out << "\n";
  }

  // member: neg_sw_limit
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "neg_sw_limit: ";
    rosidl_generator_traits::value_to_yaml(msg.neg_sw_limit, out);
    out << "\n";
  }

  // member: rated_rot_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "rated_rot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_rot_speed, out);
    out << "\n";
  }

  // member: rated_derot_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "rated_derot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_derot_speed, out);
    out << "\n";
  }

  // member: max_rot_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "max_rot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.max_rot_speed, out);
    out << "\n";
  }

  // member: max_derot_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "max_derot_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.max_derot_speed, out);
    out << "\n";
  }

  // member: rated_vel
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "rated_vel: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_vel, out);
    out << "\n";
  }

  // member: rated_devel
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "rated_devel: ";
    rosidl_generator_traits::value_to_yaml(msg.rated_devel, out);
    out << "\n";
  }

  // member: max_acc
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "max_acc: ";
    rosidl_generator_traits::value_to_yaml(msg.max_acc, out);
    out << "\n";
  }

  // member: max_dec
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "max_dec: ";
    rosidl_generator_traits::value_to_yaml(msg.max_dec, out);
    out << "\n";
  }

  // member: direction
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "direction: ";
    rosidl_generator_traits::value_to_yaml(msg.direction, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const RobotJointParam & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::RobotJointParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::RobotJointParam & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::RobotJointParam>()
{
  return "tl_ros2_interface::msg::RobotJointParam";
}

template<>
inline const char * name<tl_ros2_interface::msg::RobotJointParam>()
{
  return "tl_ros2_interface/msg/RobotJointParam";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::RobotJointParam>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::RobotJointParam>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<tl_ros2_interface::msg::RobotJointParam>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__TRAITS_HPP_
