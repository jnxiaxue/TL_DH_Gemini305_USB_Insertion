// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetPosReachable.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_pos_reachable__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetPosReachable_Request_move_type
{
public:
  explicit Init_GetPosReachable_Request_move_type(::tl_ros2_interface::srv::GetPosReachable_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetPosReachable_Request move_type(::tl_ros2_interface::srv::GetPosReachable_Request::_move_type_type arg)
  {
    msg_.move_type = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosReachable_Request msg_;
};

class Init_GetPosReachable_Request_pos
{
public:
  Init_GetPosReachable_Request_pos()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetPosReachable_Request_move_type pos(::tl_ros2_interface::srv::GetPosReachable_Request::_pos_type arg)
  {
    msg_.pos = std::move(arg);
    return Init_GetPosReachable_Request_move_type(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosReachable_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetPosReachable_Request>()
{
  return tl_ros2_interface::srv::builder::Init_GetPosReachable_Request_pos();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetPosReachable_Response_reachable
{
public:
  explicit Init_GetPosReachable_Response_reachable(::tl_ros2_interface::srv::GetPosReachable_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetPosReachable_Response reachable(::tl_ros2_interface::srv::GetPosReachable_Response::_reachable_type arg)
  {
    msg_.reachable = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosReachable_Response msg_;
};

class Init_GetPosReachable_Response_message
{
public:
  explicit Init_GetPosReachable_Response_message(::tl_ros2_interface::srv::GetPosReachable_Response & msg)
  : msg_(msg)
  {}
  Init_GetPosReachable_Response_reachable message(::tl_ros2_interface::srv::GetPosReachable_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetPosReachable_Response_reachable(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosReachable_Response msg_;
};

class Init_GetPosReachable_Response_success
{
public:
  Init_GetPosReachable_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetPosReachable_Response_message success(::tl_ros2_interface::srv::GetPosReachable_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetPosReachable_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosReachable_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetPosReachable_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetPosReachable_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__BUILDER_HPP_
