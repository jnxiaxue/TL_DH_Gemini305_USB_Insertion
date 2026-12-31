// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetGlobalPos.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_GLOBAL_POS__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_GLOBAL_POS__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_global_pos__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetGlobalPos_Request_pos_name
{
public:
  Init_GetGlobalPos_Request_pos_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::GetGlobalPos_Request pos_name(::tl_ros2_interface::srv::GetGlobalPos_Request::_pos_name_type arg)
  {
    msg_.pos_name = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetGlobalPos_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetGlobalPos_Request>()
{
  return tl_ros2_interface::srv::builder::Init_GetGlobalPos_Request_pos_name();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetGlobalPos_Response_pos
{
public:
  explicit Init_GetGlobalPos_Response_pos(::tl_ros2_interface::srv::GetGlobalPos_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetGlobalPos_Response pos(::tl_ros2_interface::srv::GetGlobalPos_Response::_pos_type arg)
  {
    msg_.pos = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetGlobalPos_Response msg_;
};

class Init_GetGlobalPos_Response_message
{
public:
  explicit Init_GetGlobalPos_Response_message(::tl_ros2_interface::srv::GetGlobalPos_Response & msg)
  : msg_(msg)
  {}
  Init_GetGlobalPos_Response_pos message(::tl_ros2_interface::srv::GetGlobalPos_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetGlobalPos_Response_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetGlobalPos_Response msg_;
};

class Init_GetGlobalPos_Response_success
{
public:
  Init_GetGlobalPos_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetGlobalPos_Response_message success(::tl_ros2_interface::srv::GetGlobalPos_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetGlobalPos_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetGlobalPos_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetGlobalPos_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetGlobalPos_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_GLOBAL_POS__BUILDER_HPP_
