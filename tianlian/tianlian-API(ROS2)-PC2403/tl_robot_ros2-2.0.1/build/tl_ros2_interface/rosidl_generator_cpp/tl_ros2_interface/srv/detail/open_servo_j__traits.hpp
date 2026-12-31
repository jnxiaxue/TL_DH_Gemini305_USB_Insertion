// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/OpenServoJ.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/open_servo_j__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const OpenServoJ_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: vmax
  {
    if (msg.vmax.size() == 0) {
      out << "vmax: []";
    } else {
      out << "vmax: [";
      size_t pending_items = msg.vmax.size();
      for (auto item : msg.vmax) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: amax
  {
    if (msg.amax.size() == 0) {
      out << "amax: []";
    } else {
      out << "amax: [";
      size_t pending_items = msg.amax.size();
      for (auto item : msg.amax) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: jmax
  {
    if (msg.jmax.size() == 0) {
      out << "jmax: []";
    } else {
      out << "jmax: [";
      size_t pending_items = msg.jmax.size();
      for (auto item : msg.jmax) {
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
  const OpenServoJ_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: vmax
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.vmax.size() == 0) {
      out << "vmax: []\n";
    } else {
      out << "vmax:\n";
      for (auto item : msg.vmax) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: amax
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.amax.size() == 0) {
      out << "amax: []\n";
    } else {
      out << "amax:\n";
      for (auto item : msg.amax) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: jmax
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.jmax.size() == 0) {
      out << "jmax: []\n";
    } else {
      out << "jmax:\n";
      for (auto item : msg.jmax) {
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

inline std::string to_yaml(const OpenServoJ_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::OpenServoJ_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::OpenServoJ_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::OpenServoJ_Request>()
{
  return "tl_ros2_interface::srv::OpenServoJ_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::OpenServoJ_Request>()
{
  return "tl_ros2_interface/srv/OpenServoJ_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::OpenServoJ_Request>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::OpenServoJ_Request>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::OpenServoJ_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const OpenServoJ_Response & msg,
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
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const OpenServoJ_Response & msg,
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
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const OpenServoJ_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::OpenServoJ_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::OpenServoJ_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::OpenServoJ_Response>()
{
  return "tl_ros2_interface::srv::OpenServoJ_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::OpenServoJ_Response>()
{
  return "tl_ros2_interface/srv/OpenServoJ_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::OpenServoJ_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::OpenServoJ_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::OpenServoJ_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::OpenServoJ>()
{
  return "tl_ros2_interface::srv::OpenServoJ";
}

template<>
inline const char * name<tl_ros2_interface::srv::OpenServoJ>()
{
  return "tl_ros2_interface/srv/OpenServoJ";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::OpenServoJ>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::OpenServoJ_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::OpenServoJ_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::OpenServoJ>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::OpenServoJ_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::OpenServoJ_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::OpenServoJ>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::OpenServoJ_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::OpenServoJ_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__TRAITS_HPP_
