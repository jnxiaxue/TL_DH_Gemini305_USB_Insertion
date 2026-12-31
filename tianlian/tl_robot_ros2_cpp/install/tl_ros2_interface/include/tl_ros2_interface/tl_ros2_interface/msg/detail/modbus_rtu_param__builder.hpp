// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ModbusRTUParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/modbus_rtu_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ModbusRTUParam_check_bit
{
public:
  explicit Init_ModbusRTUParam_check_bit(::tl_ros2_interface::msg::ModbusRTUParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ModbusRTUParam check_bit(::tl_ros2_interface::msg::ModbusRTUParam::_check_bit_type arg)
  {
    msg_.check_bit = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusRTUParam msg_;
};

class Init_ModbusRTUParam_stop_bit
{
public:
  explicit Init_ModbusRTUParam_stop_bit(::tl_ros2_interface::msg::ModbusRTUParam & msg)
  : msg_(msg)
  {}
  Init_ModbusRTUParam_check_bit stop_bit(::tl_ros2_interface::msg::ModbusRTUParam::_stop_bit_type arg)
  {
    msg_.stop_bit = std::move(arg);
    return Init_ModbusRTUParam_check_bit(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusRTUParam msg_;
};

class Init_ModbusRTUParam_data_bit
{
public:
  explicit Init_ModbusRTUParam_data_bit(::tl_ros2_interface::msg::ModbusRTUParam & msg)
  : msg_(msg)
  {}
  Init_ModbusRTUParam_stop_bit data_bit(::tl_ros2_interface::msg::ModbusRTUParam::_data_bit_type arg)
  {
    msg_.data_bit = std::move(arg);
    return Init_ModbusRTUParam_stop_bit(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusRTUParam msg_;
};

class Init_ModbusRTUParam_baudrate
{
public:
  explicit Init_ModbusRTUParam_baudrate(::tl_ros2_interface::msg::ModbusRTUParam & msg)
  : msg_(msg)
  {}
  Init_ModbusRTUParam_data_bit baudrate(::tl_ros2_interface::msg::ModbusRTUParam::_baudrate_type arg)
  {
    msg_.baudrate = std::move(arg);
    return Init_ModbusRTUParam_data_bit(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusRTUParam msg_;
};

class Init_ModbusRTUParam_port
{
public:
  explicit Init_ModbusRTUParam_port(::tl_ros2_interface::msg::ModbusRTUParam & msg)
  : msg_(msg)
  {}
  Init_ModbusRTUParam_baudrate port(::tl_ros2_interface::msg::ModbusRTUParam::_port_type arg)
  {
    msg_.port = std::move(arg);
    return Init_ModbusRTUParam_baudrate(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusRTUParam msg_;
};

class Init_ModbusRTUParam_slave_id
{
public:
  Init_ModbusRTUParam_slave_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusRTUParam_port slave_id(::tl_ros2_interface::msg::ModbusRTUParam::_slave_id_type arg)
  {
    msg_.slave_id = std::move(arg);
    return Init_ModbusRTUParam_port(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusRTUParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ModbusRTUParam>()
{
  return tl_ros2_interface::msg::builder::Init_ModbusRTUParam_slave_id();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__BUILDER_HPP_
