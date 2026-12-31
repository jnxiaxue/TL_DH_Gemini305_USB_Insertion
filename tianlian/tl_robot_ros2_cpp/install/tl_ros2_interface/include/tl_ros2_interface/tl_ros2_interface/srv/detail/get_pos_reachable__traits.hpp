// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/GetPosReachable.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/get_pos_reachable__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetPosReachable_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: pos
  {
    if (msg.pos.size() == 0) {
      out << "pos: []";
    } else {
      out << "pos: [";
      size_t pending_items = msg.pos.size();
      for (auto item : msg.pos) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: move_type
  {
    out << "move_type: ";
    rosidl_generator_traits::value_to_yaml(msg.move_type, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GetPosReachable_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: pos
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.pos.size() == 0) {
      out << "pos: []\n";
    } else {
      out << "pos:\n";
      for (auto item : msg.pos) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: move_type
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "move_type: ";
    rosidl_generator_traits::value_to_yaml(msg.move_type, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GetPosReachable_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetPosReachable_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetPosReachable_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetPosReachable_Request>()
{
  return "tl_ros2_interface::srv::GetPosReachable_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetPosReachable_Request>()
{
  return "tl_ros2_interface/srv/GetPosReachable_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetPosReachable_Request>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetPosReachable_Request>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetPosReachable_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetPosReachable_Response & msg,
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

  // member: reachable
  {
    out << "reachable: ";
    rosidl_generator_traits::value_to_yaml(msg.reachable, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GetPosReachable_Response & msg,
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

  // member: reachable
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "reachable: ";
    rosidl_generator_traits::value_to_yaml(msg.reachable, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GetPosReachable_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetPosReachable_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetPosReachable_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetPosReachable_Response>()
{
  return "tl_ros2_interface::srv::GetPosReachable_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetPosReachable_Response>()
{
  return "tl_ros2_interface/srv/GetPosReachable_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetPosReachable_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetPosReachable_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetPosReachable_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::GetPosReachable>()
{
  return "tl_ros2_interface::srv::GetPosReachable";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetPosReachable>()
{
  return "tl_ros2_interface/srv/GetPosReachable";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetPosReachable>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::GetPosReachable_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::GetPosReachable_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetPosReachable>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::GetPosReachable_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::GetPosReachable_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::GetPosReachable>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::GetPosReachable_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::GetPosReachable_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__TRAITS_HPP_
