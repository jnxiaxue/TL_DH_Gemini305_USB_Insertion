// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/GetRobotState.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/get_robot_state__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetRobotState_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: channel
  {
    out << "channel: ";
    rosidl_generator_traits::value_to_yaml(msg.channel, out);
    out << ", ";
  }

  // member: stop
  {
    out << "stop: ";
    rosidl_generator_traits::value_to_yaml(msg.stop, out);
    out << ", ";
  }

  // member: mode
  {
    out << "mode: ";
    rosidl_generator_traits::value_to_yaml(msg.mode, out);
    out << ", ";
  }

  // member: interval
  {
    out << "interval: ";
    rosidl_generator_traits::value_to_yaml(msg.interval, out);
    out << ", ";
  }

  // member: io_state
  {
    out << "io_state: ";
    rosidl_generator_traits::value_to_yaml(msg.io_state, out);
    out << ", ";
  }

  // member: position
  {
    out << "position: ";
    rosidl_generator_traits::value_to_yaml(msg.position, out);
    out << ", ";
  }

  // member: detail_motion_pos
  {
    out << "detail_motion_pos: ";
    rosidl_generator_traits::value_to_yaml(msg.detail_motion_pos, out);
    out << ", ";
  }

  // member: pos_sum
  {
    out << "pos_sum: ";
    rosidl_generator_traits::value_to_yaml(msg.pos_sum, out);
    out << ", ";
  }

  // member: io_port
  {
    if (msg.io_port.size() == 0) {
      out << "io_port: []";
    } else {
      out << "io_port: [";
      size_t pending_items = msg.io_port.size();
      for (auto item : msg.io_port) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: optional
  {
    if (msg.optional.size() == 0) {
      out << "optional: []";
    } else {
      out << "optional: [";
      size_t pending_items = msg.optional.size();
      for (auto item : msg.optional) {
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
  const GetRobotState_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: channel
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "channel: ";
    rosidl_generator_traits::value_to_yaml(msg.channel, out);
    out << "\n";
  }

  // member: stop
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "stop: ";
    rosidl_generator_traits::value_to_yaml(msg.stop, out);
    out << "\n";
  }

  // member: mode
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "mode: ";
    rosidl_generator_traits::value_to_yaml(msg.mode, out);
    out << "\n";
  }

  // member: interval
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "interval: ";
    rosidl_generator_traits::value_to_yaml(msg.interval, out);
    out << "\n";
  }

  // member: io_state
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "io_state: ";
    rosidl_generator_traits::value_to_yaml(msg.io_state, out);
    out << "\n";
  }

  // member: position
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "position: ";
    rosidl_generator_traits::value_to_yaml(msg.position, out);
    out << "\n";
  }

  // member: detail_motion_pos
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "detail_motion_pos: ";
    rosidl_generator_traits::value_to_yaml(msg.detail_motion_pos, out);
    out << "\n";
  }

  // member: pos_sum
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "pos_sum: ";
    rosidl_generator_traits::value_to_yaml(msg.pos_sum, out);
    out << "\n";
  }

  // member: io_port
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.io_port.size() == 0) {
      out << "io_port: []\n";
    } else {
      out << "io_port:\n";
      for (auto item : msg.io_port) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: optional
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.optional.size() == 0) {
      out << "optional: []\n";
    } else {
      out << "optional:\n";
      for (auto item : msg.optional) {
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

inline std::string to_yaml(const GetRobotState_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetRobotState_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetRobotState_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetRobotState_Request>()
{
  return "tl_ros2_interface::srv::GetRobotState_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetRobotState_Request>()
{
  return "tl_ros2_interface/srv/GetRobotState_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetRobotState_Request>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetRobotState_Request>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetRobotState_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetRobotState_Response & msg,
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
  const GetRobotState_Response & msg,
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

inline std::string to_yaml(const GetRobotState_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetRobotState_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetRobotState_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetRobotState_Response>()
{
  return "tl_ros2_interface::srv::GetRobotState_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetRobotState_Response>()
{
  return "tl_ros2_interface/srv/GetRobotState_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetRobotState_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetRobotState_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetRobotState_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::GetRobotState>()
{
  return "tl_ros2_interface::srv::GetRobotState";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetRobotState>()
{
  return "tl_ros2_interface/srv/GetRobotState";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetRobotState>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::GetRobotState_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::GetRobotState_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetRobotState>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::GetRobotState_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::GetRobotState_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::GetRobotState>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::GetRobotState_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::GetRobotState_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__TRAITS_HPP_
