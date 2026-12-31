// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/ModbusWrite.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_WRITE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_WRITE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/modbus_write__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_ModbusWrite_Request_master_param
{
public:
  explicit Init_ModbusWrite_Request_master_param(::tl_ros2_interface::srv::ModbusWrite_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::ModbusWrite_Request master_param(::tl_ros2_interface::srv::ModbusWrite_Request::_master_param_type arg)
  {
    msg_.master_param = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusWrite_Request msg_;
};

class Init_ModbusWrite_Request_data
{
public:
  explicit Init_ModbusWrite_Request_data(::tl_ros2_interface::srv::ModbusWrite_Request & msg)
  : msg_(msg)
  {}
  Init_ModbusWrite_Request_master_param data(::tl_ros2_interface::srv::ModbusWrite_Request::_data_type arg)
  {
    msg_.data = std::move(arg);
    return Init_ModbusWrite_Request_master_param(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusWrite_Request msg_;
};

class Init_ModbusWrite_Request_addr
{
public:
  explicit Init_ModbusWrite_Request_addr(::tl_ros2_interface::srv::ModbusWrite_Request & msg)
  : msg_(msg)
  {}
  Init_ModbusWrite_Request_data addr(::tl_ros2_interface::srv::ModbusWrite_Request::_addr_type arg)
  {
    msg_.addr = std::move(arg);
    return Init_ModbusWrite_Request_data(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusWrite_Request msg_;
};

class Init_ModbusWrite_Request_master_id
{
public:
  Init_ModbusWrite_Request_master_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusWrite_Request_addr master_id(::tl_ros2_interface::srv::ModbusWrite_Request::_master_id_type arg)
  {
    msg_.master_id = std::move(arg);
    return Init_ModbusWrite_Request_addr(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusWrite_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::ModbusWrite_Request>()
{
  return tl_ros2_interface::srv::builder::Init_ModbusWrite_Request_master_id();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_ModbusWrite_Response_message
{
public:
  explicit Init_ModbusWrite_Response_message(::tl_ros2_interface::srv::ModbusWrite_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::ModbusWrite_Response message(::tl_ros2_interface::srv::ModbusWrite_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusWrite_Response msg_;
};

class Init_ModbusWrite_Response_success
{
public:
  Init_ModbusWrite_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusWrite_Response_message success(::tl_ros2_interface::srv::ModbusWrite_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_ModbusWrite_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusWrite_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::ModbusWrite_Response>()
{
  return tl_ros2_interface::srv::builder::Init_ModbusWrite_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_WRITE__BUILDER_HPP_
