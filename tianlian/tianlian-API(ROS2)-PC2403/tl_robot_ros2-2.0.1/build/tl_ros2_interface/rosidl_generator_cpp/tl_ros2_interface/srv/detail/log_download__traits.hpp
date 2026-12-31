// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/LogDownload.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/log_download__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const LogDownload_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: count
  {
    out << "count: ";
    rosidl_generator_traits::value_to_yaml(msg.count, out);
    out << ", ";
  }

  // member: directory_path
  {
    out << "directory_path: ";
    rosidl_generator_traits::value_to_yaml(msg.directory_path, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const LogDownload_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: count
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "count: ";
    rosidl_generator_traits::value_to_yaml(msg.count, out);
    out << "\n";
  }

  // member: directory_path
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "directory_path: ";
    rosidl_generator_traits::value_to_yaml(msg.directory_path, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const LogDownload_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::LogDownload_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::LogDownload_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::LogDownload_Request>()
{
  return "tl_ros2_interface::srv::LogDownload_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::LogDownload_Request>()
{
  return "tl_ros2_interface/srv/LogDownload_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::LogDownload_Request>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::LogDownload_Request>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::LogDownload_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const LogDownload_Response & msg,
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
  const LogDownload_Response & msg,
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

inline std::string to_yaml(const LogDownload_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::LogDownload_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::LogDownload_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::LogDownload_Response>()
{
  return "tl_ros2_interface::srv::LogDownload_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::LogDownload_Response>()
{
  return "tl_ros2_interface/srv/LogDownload_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::LogDownload_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::LogDownload_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::LogDownload_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::LogDownload>()
{
  return "tl_ros2_interface::srv::LogDownload";
}

template<>
inline const char * name<tl_ros2_interface::srv::LogDownload>()
{
  return "tl_ros2_interface/srv/LogDownload";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::LogDownload>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::LogDownload_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::LogDownload_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::LogDownload>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::LogDownload_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::LogDownload_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::LogDownload>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::LogDownload_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::LogDownload_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__TRAITS_HPP_
