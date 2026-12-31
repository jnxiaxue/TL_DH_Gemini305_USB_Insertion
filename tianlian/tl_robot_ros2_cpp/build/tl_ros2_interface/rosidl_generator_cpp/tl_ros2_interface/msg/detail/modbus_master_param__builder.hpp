// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ModbusMasterParam_rtu
{
public:
  explicit Init_ModbusMasterParam_rtu(::tl_ros2_interface::msg::ModbusMasterParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ModbusMasterParam rtu(::tl_ros2_interface::msg::ModbusMasterParam::_rtu_type arg)
  {
    msg_.rtu = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusMasterParam msg_;
};

class Init_ModbusMasterParam_tcp
{
public:
  explicit Init_ModbusMasterParam_tcp(::tl_ros2_interface::msg::ModbusMasterParam & msg)
  : msg_(msg)
  {}
  Init_ModbusMasterParam_rtu tcp(::tl_ros2_interface::msg::ModbusMasterParam::_tcp_type arg)
  {
    msg_.tcp = std::move(arg);
    return Init_ModbusMasterParam_rtu(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusMasterParam msg_;
};

class Init_ModbusMasterParam_start_addr
{
public:
  explicit Init_ModbusMasterParam_start_addr(::tl_ros2_interface::msg::ModbusMasterParam & msg)
  : msg_(msg)
  {}
  Init_ModbusMasterParam_tcp start_addr(::tl_ros2_interface::msg::ModbusMasterParam::_start_addr_type arg)
  {
    msg_.start_addr = std::move(arg);
    return Init_ModbusMasterParam_tcp(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusMasterParam msg_;
};

class Init_ModbusMasterParam_type
{
public:
  Init_ModbusMasterParam_type()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusMasterParam_start_addr type(::tl_ros2_interface::msg::ModbusMasterParam::_type_type arg)
  {
    msg_.type = std::move(arg);
    return Init_ModbusMasterParam_start_addr(msg_);
  }

private:
  ::tl_ros2_interface::msg::ModbusMasterParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ModbusMasterParam>()
{
  return tl_ros2_interface::msg::builder::Init_ModbusMasterParam_type();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__BUILDER_HPP_
