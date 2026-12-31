// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/RestoreDefaultDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__RESTORE_DEFAULT_DH_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__RESTORE_DEFAULT_DH_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/restore_default_dh_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_RestoreDefaultDHParam_Request_robot_num
{
public:
  Init_RestoreDefaultDHParam_Request_robot_num()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::RestoreDefaultDHParam_Request robot_num(::tl_ros2_interface::srv::RestoreDefaultDHParam_Request::_robot_num_type arg)
  {
    msg_.robot_num = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::RestoreDefaultDHParam_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::RestoreDefaultDHParam_Request>()
{
  return tl_ros2_interface::srv::builder::Init_RestoreDefaultDHParam_Request_robot_num();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_RestoreDefaultDHParam_Response_message
{
public:
  explicit Init_RestoreDefaultDHParam_Response_message(::tl_ros2_interface::srv::RestoreDefaultDHParam_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::RestoreDefaultDHParam_Response message(::tl_ros2_interface::srv::RestoreDefaultDHParam_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::RestoreDefaultDHParam_Response msg_;
};

class Init_RestoreDefaultDHParam_Response_success
{
public:
  Init_RestoreDefaultDHParam_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RestoreDefaultDHParam_Response_message success(::tl_ros2_interface::srv::RestoreDefaultDHParam_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_RestoreDefaultDHParam_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::RestoreDefaultDHParam_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::RestoreDefaultDHParam_Response>()
{
  return tl_ros2_interface::srv::builder::Init_RestoreDefaultDHParam_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__RESTORE_DEFAULT_DH_PARAM__BUILDER_HPP_
