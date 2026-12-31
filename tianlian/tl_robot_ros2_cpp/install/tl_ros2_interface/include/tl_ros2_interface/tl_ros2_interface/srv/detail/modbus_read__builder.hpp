// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/ModbusRead.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/modbus_read__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_ModbusRead_Request_master_param
{
public:
  explicit Init_ModbusRead_Request_master_param(::tl_ros2_interface::srv::ModbusRead_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::ModbusRead_Request master_param(::tl_ros2_interface::srv::ModbusRead_Request::_master_param_type arg)
  {
    msg_.master_param = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Request msg_;
};

class Init_ModbusRead_Request_quantity
{
public:
  explicit Init_ModbusRead_Request_quantity(::tl_ros2_interface::srv::ModbusRead_Request & msg)
  : msg_(msg)
  {}
  Init_ModbusRead_Request_master_param quantity(::tl_ros2_interface::srv::ModbusRead_Request::_quantity_type arg)
  {
    msg_.quantity = std::move(arg);
    return Init_ModbusRead_Request_master_param(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Request msg_;
};

class Init_ModbusRead_Request_addr
{
public:
  explicit Init_ModbusRead_Request_addr(::tl_ros2_interface::srv::ModbusRead_Request & msg)
  : msg_(msg)
  {}
  Init_ModbusRead_Request_quantity addr(::tl_ros2_interface::srv::ModbusRead_Request::_addr_type arg)
  {
    msg_.addr = std::move(arg);
    return Init_ModbusRead_Request_quantity(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Request msg_;
};

class Init_ModbusRead_Request_master_id
{
public:
  Init_ModbusRead_Request_master_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusRead_Request_addr master_id(::tl_ros2_interface::srv::ModbusRead_Request::_master_id_type arg)
  {
    msg_.master_id = std::move(arg);
    return Init_ModbusRead_Request_addr(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::ModbusRead_Request>()
{
  return tl_ros2_interface::srv::builder::Init_ModbusRead_Request_master_id();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_ModbusRead_Response_data
{
public:
  explicit Init_ModbusRead_Response_data(::tl_ros2_interface::srv::ModbusRead_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::ModbusRead_Response data(::tl_ros2_interface::srv::ModbusRead_Response::_data_type arg)
  {
    msg_.data = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Response msg_;
};

class Init_ModbusRead_Response_message
{
public:
  explicit Init_ModbusRead_Response_message(::tl_ros2_interface::srv::ModbusRead_Response & msg)
  : msg_(msg)
  {}
  Init_ModbusRead_Response_data message(::tl_ros2_interface::srv::ModbusRead_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_ModbusRead_Response_data(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Response msg_;
};

class Init_ModbusRead_Response_success
{
public:
  Init_ModbusRead_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ModbusRead_Response_message success(::tl_ros2_interface::srv::ModbusRead_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_ModbusRead_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::ModbusRead_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::ModbusRead_Response>()
{
  return tl_ros2_interface::srv::builder::Init_ModbusRead_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__BUILDER_HPP_
