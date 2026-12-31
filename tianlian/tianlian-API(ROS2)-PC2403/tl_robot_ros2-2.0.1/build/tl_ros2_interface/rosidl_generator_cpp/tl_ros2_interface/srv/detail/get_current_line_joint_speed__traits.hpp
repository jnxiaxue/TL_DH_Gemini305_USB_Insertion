// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/GetCurrentLineJointSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/get_current_line_joint_speed__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetCurrentLineJointSpeed_Request & msg,
  std::ostream & out)
{
  (void)msg;
  out << "null";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GetCurrentLineJointSpeed_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  (void)msg;
  (void)indentation;
  out << "null\n";
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GetCurrentLineJointSpeed_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>()
{
  return "tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>()
{
  return "tl_ros2_interface/srv/GetCurrentLineJointSpeed_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetCurrentLineJointSpeed_Response & msg,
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

  // member: line_speed
  {
    out << "line_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.line_speed, out);
    out << ", ";
  }

  // member: joint_speed
  {
    if (msg.joint_speed.size() == 0) {
      out << "joint_speed: []";
    } else {
      out << "joint_speed: [";
      size_t pending_items = msg.joint_speed.size();
      for (auto item : msg.joint_speed) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: joint_speed_sync
  {
    if (msg.joint_speed_sync.size() == 0) {
      out << "joint_speed_sync: []";
    } else {
      out << "joint_speed_sync: [";
      size_t pending_items = msg.joint_speed_sync.size();
      for (auto item : msg.joint_speed_sync) {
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
  const GetCurrentLineJointSpeed_Response & msg,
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

  // member: line_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "line_speed: ";
    rosidl_generator_traits::value_to_yaml(msg.line_speed, out);
    out << "\n";
  }

  // member: joint_speed
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.joint_speed.size() == 0) {
      out << "joint_speed: []\n";
    } else {
      out << "joint_speed:\n";
      for (auto item : msg.joint_speed) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: joint_speed_sync
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.joint_speed_sync.size() == 0) {
      out << "joint_speed_sync: []\n";
    } else {
      out << "joint_speed_sync:\n";
      for (auto item : msg.joint_speed_sync) {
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

inline std::string to_yaml(const GetCurrentLineJointSpeed_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>()
{
  return "tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>()
{
  return "tl_ros2_interface/srv/GetCurrentLineJointSpeed_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::GetCurrentLineJointSpeed>()
{
  return "tl_ros2_interface::srv::GetCurrentLineJointSpeed";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetCurrentLineJointSpeed>()
{
  return "tl_ros2_interface/srv/GetCurrentLineJointSpeed";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::GetCurrentLineJointSpeed>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__TRAITS_HPP_
