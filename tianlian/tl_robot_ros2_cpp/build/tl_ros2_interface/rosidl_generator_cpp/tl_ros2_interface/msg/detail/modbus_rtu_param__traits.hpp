// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/ModbusRTUParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/modbus_rtu_param__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const ModbusRTUParam & msg,
  std::ostream & out)
{
  out << "{";
  // member: slave_id
  {
    out << "slave_id: ";
    rosidl_generator_traits::value_to_yaml(msg.slave_id, out);
    out << ", ";
  }

  // member: port
  {
    out << "port: ";
    rosidl_generator_traits::value_to_yaml(msg.port, out);
    out << ", ";
  }

  // member: baudrate
  {
    out << "baudrate: ";
    rosidl_generator_traits::value_to_yaml(msg.baudrate, out);
    out << ", ";
  }

  // member: data_bit
  {
    out << "data_bit: ";
    rosidl_generator_traits::value_to_yaml(msg.data_bit, out);
    out << ", ";
  }

  // member: stop_bit
  {
    out << "stop_bit: ";
    rosidl_generator_traits::value_to_yaml(msg.stop_bit, out);
    out << ", ";
  }

  // member: check_bit
  {
    out << "check_bit: ";
    rosidl_generator_traits::value_to_yaml(msg.check_bit, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const ModbusRTUParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: slave_id
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "slave_id: ";
    rosidl_generator_traits::value_to_yaml(msg.slave_id, out);
    out << "\n";
  }

  // member: port
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "port: ";
    rosidl_generator_traits::value_to_yaml(msg.port, out);
    out << "\n";
  }

  // member: baudrate
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "baudrate: ";
    rosidl_generator_traits::value_to_yaml(msg.baudrate, out);
    out << "\n";
  }

  // member: data_bit
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "data_bit: ";
    rosidl_generator_traits::value_to_yaml(msg.data_bit, out);
    out << "\n";
  }

  // member: stop_bit
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "stop_bit: ";
    rosidl_generator_traits::value_to_yaml(msg.stop_bit, out);
    out << "\n";
  }

  // member: check_bit
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "check_bit: ";
    rosidl_generator_traits::value_to_yaml(msg.check_bit, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const ModbusRTUParam & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::ModbusRTUParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::ModbusRTUParam & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::ModbusRTUParam>()
{
  return "tl_ros2_interface::msg::ModbusRTUParam";
}

template<>
inline const char * name<tl_ros2_interface::msg::ModbusRTUParam>()
{
  return "tl_ros2_interface/msg/ModbusRTUParam";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::ModbusRTUParam>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::ModbusRTUParam>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::ModbusRTUParam>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__TRAITS_HPP_
