// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_DH_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_DH_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_dh_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{


}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetDHParam_Request>()
{
  return ::tl_ros2_interface::srv::GetDHParam_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetDHParam_Response_param
{
public:
  explicit Init_GetDHParam_Response_param(::tl_ros2_interface::srv::GetDHParam_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetDHParam_Response param(::tl_ros2_interface::srv::GetDHParam_Response::_param_type arg)
  {
    msg_.param = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDHParam_Response msg_;
};

class Init_GetDHParam_Response_message
{
public:
  explicit Init_GetDHParam_Response_message(::tl_ros2_interface::srv::GetDHParam_Response & msg)
  : msg_(msg)
  {}
  Init_GetDHParam_Response_param message(::tl_ros2_interface::srv::GetDHParam_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetDHParam_Response_param(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDHParam_Response msg_;
};

class Init_GetDHParam_Response_success
{
public:
  Init_GetDHParam_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetDHParam_Response_message success(::tl_ros2_interface::srv::GetDHParam_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetDHParam_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetDHParam_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetDHParam_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetDHParam_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_DH_PARAM__BUILDER_HPP_
