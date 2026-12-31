// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/SetControllerIP.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/set_controller_ip__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetControllerIP_Request_dns
{
public:
  explicit Init_SetControllerIP_Request_dns(::tl_ros2_interface::srv::SetControllerIP_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetControllerIP_Request dns(::tl_ros2_interface::srv::SetControllerIP_Request::_dns_type arg)
  {
    msg_.dns = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetControllerIP_Request msg_;
};

class Init_SetControllerIP_Request_gateway
{
public:
  explicit Init_SetControllerIP_Request_gateway(::tl_ros2_interface::srv::SetControllerIP_Request & msg)
  : msg_(msg)
  {}
  Init_SetControllerIP_Request_dns gateway(::tl_ros2_interface::srv::SetControllerIP_Request::_gateway_type arg)
  {
    msg_.gateway = std::move(arg);
    return Init_SetControllerIP_Request_dns(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetControllerIP_Request msg_;
};

class Init_SetControllerIP_Request_addr
{
public:
  explicit Init_SetControllerIP_Request_addr(::tl_ros2_interface::srv::SetControllerIP_Request & msg)
  : msg_(msg)
  {}
  Init_SetControllerIP_Request_gateway addr(::tl_ros2_interface::srv::SetControllerIP_Request::_addr_type arg)
  {
    msg_.addr = std::move(arg);
    return Init_SetControllerIP_Request_gateway(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetControllerIP_Request msg_;
};

class Init_SetControllerIP_Request_name
{
public:
  Init_SetControllerIP_Request_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetControllerIP_Request_addr name(::tl_ros2_interface::srv::SetControllerIP_Request::_name_type arg)
  {
    msg_.name = std::move(arg);
    return Init_SetControllerIP_Request_addr(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetControllerIP_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetControllerIP_Request>()
{
  return tl_ros2_interface::srv::builder::Init_SetControllerIP_Request_name();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetControllerIP_Response_message
{
public:
  explicit Init_SetControllerIP_Response_message(::tl_ros2_interface::srv::SetControllerIP_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetControllerIP_Response message(::tl_ros2_interface::srv::SetControllerIP_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetControllerIP_Response msg_;
};

class Init_SetControllerIP_Response_success
{
public:
  Init_SetControllerIP_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetControllerIP_Response_message success(::tl_ros2_interface::srv::SetControllerIP_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_SetControllerIP_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetControllerIP_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetControllerIP_Response>()
{
  return tl_ros2_interface::srv::builder::Init_SetControllerIP_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__BUILDER_HPP_
