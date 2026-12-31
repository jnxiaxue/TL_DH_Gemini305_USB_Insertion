// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/GetRobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/get_robot_joint_param__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetRobotJointParam_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: id
  {
    out << "id: ";
    rosidl_generator_traits::value_to_yaml(msg.id, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GetRobotJointParam_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: id
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "id: ";
    rosidl_generator_traits::value_to_yaml(msg.id, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GetRobotJointParam_Request & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_generator_traits
{

[[deprecated("use tl_ros2_interface::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const tl_ros2_interface::srv::GetRobotJointParam_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetRobotJointParam_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetRobotJointParam_Request>()
{
  return "tl_ros2_interface::srv::GetRobotJointParam_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetRobotJointParam_Request>()
{
  return "tl_ros2_interface/srv/GetRobotJointParam_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetRobotJointParam_Request>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetRobotJointParam_Request>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<tl_ros2_interface::srv::GetRobotJointParam_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

// Include directives for member types
// Member 'param'
#include "tl_ros2_interface/msg/detail/robot_joint_param__traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetRobotJointParam_Response & msg,
  std::ostream & out)
{
  out << "{";
  // member: success
  {
    out << "success: ";
    rosidl_generator_traits::value_to_yaml(msg.success, out);
    out << ", ";
  }

  // member: message
  {
    out << "message: ";
    rosidl_generator_traits::value_to_yaml(msg.message, out);
    out << ", ";
  }

  // member: param
  {
    out << "param: ";
    to_flow_style_yaml(msg.param, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GetRobotJointParam_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: success
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "success: ";
    rosidl_generator_traits::value_to_yaml(msg.success, out);
    out << "\n";
  }

  // member: message
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "message: ";
    rosidl_generator_traits::value_to_yaml(msg.message, out);
    out << "\n";
  }

  // member: param
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "param:\n";
    to_block_style_yaml(msg.param, out, indentation + 2);
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GetRobotJointParam_Response & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_generator_traits
{

[[deprecated("use tl_ros2_interface::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const tl_ros2_interface::srv::GetRobotJointParam_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetRobotJointParam_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetRobotJointParam_Response>()
{
  return "tl_ros2_interface::srv::GetRobotJointParam_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetRobotJointParam_Response>()
{
  return "tl_ros2_interface/srv/GetRobotJointParam_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetRobotJointParam_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetRobotJointParam_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetRobotJointParam_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::GetRobotJointParam>()
{
  return "tl_ros2_interface::srv::GetRobotJointParam";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetRobotJointParam>()
{
  return "tl_ros2_interface/srv/GetRobotJointParam";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetRobotJointParam>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::GetRobotJointParam_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::GetRobotJointParam_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetRobotJointParam>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::GetRobotJointParam_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::GetRobotJointParam_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::GetRobotJointParam>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::GetRobotJointParam_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::GetRobotJointParam_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__TRAITS_HPP_
