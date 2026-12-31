// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/GetJointVoltage.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/get_joint_voltage__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetJointVoltage_Request & msg,
  std::ostream & out)
{
  (void)msg;
  out << "null";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const GetJointVoltage_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  (void)msg;
  (void)indentation;
  out << "null\n";
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const GetJointVoltage_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetJointVoltage_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetJointVoltage_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetJointVoltage_Request>()
{
  return "tl_ros2_interface::srv::GetJointVoltage_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetJointVoltage_Request>()
{
  return "tl_ros2_interface/srv/GetJointVoltage_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetJointVoltage_Request>
  : std::integral_constant<bool, true> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetJointVoltage_Request>
  : std::integral_constant<bool, true> {};

template<>
struct is_message<tl_ros2_interface::srv::GetJointVoltage_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const GetJointVoltage_Response & msg,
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
    out << ", ";
  }

  // member: positioner_voltage
  {
    if (msg.positioner_voltage.size() == 0) {
      out << "positioner_voltage: []";
    } else {
      out << "positioner_voltage: [";
      size_t pending_items = msg.positioner_voltage.size();
      for (auto item : msg.positioner_voltage) {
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
  const GetJointVoltage_Response & msg,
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

  // member: positioner_voltage
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.positioner_voltage.size() == 0) {
      out << "positioner_voltage: []\n";
    } else {
      out << "positioner_voltage:\n";
      for (auto item : msg.positioner_voltage) {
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

inline std::string to_yaml(const GetJointVoltage_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::GetJointVoltage_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::GetJointVoltage_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::GetJointVoltage_Response>()
{
  return "tl_ros2_interface::srv::GetJointVoltage_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetJointVoltage_Response>()
{
  return "tl_ros2_interface/srv/GetJointVoltage_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetJointVoltage_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetJointVoltage_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::GetJointVoltage_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::GetJointVoltage>()
{
  return "tl_ros2_interface::srv::GetJointVoltage";
}

template<>
inline const char * name<tl_ros2_interface::srv::GetJointVoltage>()
{
  return "tl_ros2_interface/srv/GetJointVoltage";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::GetJointVoltage>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::GetJointVoltage_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::GetJointVoltage_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::GetJointVoltage>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::GetJointVoltage_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::GetJointVoltage_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::GetJointVoltage>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::GetJointVoltage_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::GetJointVoltage_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__TRAITS_HPP_
