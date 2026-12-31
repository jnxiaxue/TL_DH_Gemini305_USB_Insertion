// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

// Include directives for member types
// Member 'tcp'
#include "tl_ros2_interface/msg/detail/modbus_tcp_param__traits.hpp"
// Member 'rtu'
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const ModbusMasterParam & msg,
  std::ostream & out)
{
  out << "{";
  // member: type
  {
    out << "type: ";
    rosidl_generator_traits::value_to_yaml(msg.type, out);
    out << ", ";
  }

  // member: start_addr
  {
    out << "start_addr: ";
    rosidl_generator_traits::value_to_yaml(msg.start_addr, out);
    out << ", ";
  }

  // member: tcp
  {
    out << "tcp: ";
    to_flow_style_yaml(msg.tcp, out);
    out << ", ";
  }

  // member: rtu
  {
    out << "rtu: ";
    to_flow_style_yaml(msg.rtu, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const ModbusMasterParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: type
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "type: ";
    rosidl_generator_traits::value_to_yaml(msg.type, out);
    out << "\n";
  }

  // member: start_addr
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "start_addr: ";
    rosidl_generator_traits::value_to_yaml(msg.start_addr, out);
    out << "\n";
  }

  // member: tcp
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "tcp:\n";
    to_block_style_yaml(msg.tcp, out, indentation + 2);
  }

  // member: rtu
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "rtu:\n";
    to_block_style_yaml(msg.rtu, out, indentation + 2);
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const ModbusMasterParam & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::ModbusMasterParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::ModbusMasterParam & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::ModbusMasterParam>()
{
  return "tl_ros2_interface::msg::ModbusMasterParam";
}

template<>
inline const char * name<tl_ros2_interface::msg::ModbusMasterParam>()
{
  return "tl_ros2_interface/msg/ModbusMasterParam";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::ModbusMasterParam>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::ModbusMasterParam>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::ModbusMasterParam>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__TRAITS_HPP_
