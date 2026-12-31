// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ModbusTCPParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/modbus_tcp_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ModbusTCPParam_port
{
public:
  explicit Init_ModbusTCPParam_port(::tl_ros2_interface::msg::ModbusTCPParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ModbusTCPParam port(::tl_ros2_interface::msg::ModbusTCPParam::_port_type arg)
  {
    msg_.port = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusTCPParam msg_;
};

class Init_ModbusTCPParam_ip
{
public:
  Init_ModbusTCPParam_ip()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusTCPParam_port ip(::tl_ros2_interface::msg::ModbusTCPParam::_ip_type arg)
  {
    msg_.ip = std::move(arg);
    return Init_ModbusTCPParam_port(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusTCPParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ModbusTCPParam>()
{
  return tl_ros2_interface::msg::builder::Init_ModbusTCPParam_ip();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__BUILDER_HPP_
