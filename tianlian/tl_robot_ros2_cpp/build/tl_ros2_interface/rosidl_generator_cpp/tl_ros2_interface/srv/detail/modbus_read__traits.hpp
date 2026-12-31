// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/ModbusRead.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/modbus_read__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

// Include directives for member types
// Member 'master_param'
#include "tl_ros2_interface/msg/detail/modbus_master_param__traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const ModbusRead_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: master_id
  {
    out << "master_id: ";
    rosidl_generator_traits::value_to_yaml(msg.master_id, out);
    out << ", ";
  }

  // member: addr
  {
    out << "addr: ";
    rosidl_generator_traits::value_to_yaml(msg.addr, out);
    out << ", ";
  }

  // member: quantity
  {
    out << "quantity: ";
    rosidl_generator_traits::value_to_yaml(msg.quantity, out);
    out << ", ";
  }

  // member: master_param
  {
    out << "master_param: ";
    to_flow_style_yaml(msg.master_param, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const ModbusRead_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: master_id
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "master_id: ";
    rosidl_generator_traits::value_to_yaml(msg.master_id, out);
    out << "\n";
  }

  // member: addr
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "addr: ";
    rosidl_generator_traits::value_to_yaml(msg.addr, out);
    out << "\n";
  }

  // member: quantity
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "quantity: ";
    rosidl_generator_traits::value_to_yaml(msg.quantity, out);
    out << "\n";
  }

  // member: master_param
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "master_param:\n";
    to_block_style_yaml(msg.master_param, out, indentation + 2);
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const ModbusRead_Request & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::ModbusRead_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::ModbusRead_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::ModbusRead_Request>()
{
  return "tl_ros2_interface::srv::ModbusRead_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::ModbusRead_Request>()
{
  return "tl_ros2_interface/srv/ModbusRead_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::ModbusRead_Request>
  : std::integral_constant<bool, has_fixed_size<tl_ros2_interface::msg::ModbusMasterParam>::value> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::ModbusRead_Request>
  : std::integral_constant<bool, has_bounded_size<tl_ros2_interface::msg::ModbusMasterParam>::value> {};

template<>
struct is_message<tl_ros2_interface::srv::ModbusRead_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const ModbusRead_Response & msg,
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

  // member: data
  {
    if (msg.data.size() == 0) {
      out << "data: []";
    } else {
      out << "data: [";
      size_t pending_items = msg.data.size();
      for (auto item : msg.data) {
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
  const ModbusRead_Response & msg,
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

  // member: data
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.data.size() == 0) {
      out << "data: []\n";
    } else {
      out << "data:\n";
      for (auto item : msg.data) {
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

inline std::string to_yaml(const ModbusRead_Response & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::srv::ModbusRead_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::ModbusRead_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::ModbusRead_Response>()
{
  return "tl_ros2_interface::srv::ModbusRead_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::ModbusRead_Response>()
{
  return "tl_ros2_interface/srv/ModbusRead_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::ModbusRead_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::ModbusRead_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::ModbusRead_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::ModbusRead>()
{
  return "tl_ros2_interface::srv::ModbusRead";
}

template<>
inline const char * name<tl_ros2_interface::srv::ModbusRead>()
{
  return "tl_ros2_interface/srv/ModbusRead";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::ModbusRead>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::ModbusRead_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::ModbusRead_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::ModbusRead>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::ModbusRead_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::ModbusRead_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::ModbusRead>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::ModbusRead_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::ModbusRead_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__TRAITS_HPP_
