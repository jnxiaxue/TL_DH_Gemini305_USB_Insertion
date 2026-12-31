// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/SetUserCoord.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_USER_COORD__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_USER_COORD__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/set_user_coord__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetUserCoord_Request_pos
{
public:
  explicit Init_SetUserCoord_Request_pos(::tl_ros2_interface::srv::SetUserCoord_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetUserCoord_Request pos(::tl_ros2_interface::srv::SetUserCoord_Request::_pos_type arg)
  {
    msg_.pos = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetUserCoord_Request msg_;
};

class Init_SetUserCoord_Request_user_num
{
public:
  Init_SetUserCoord_Request_user_num()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetUserCoord_Request_pos user_num(::tl_ros2_interface::srv::SetUserCoord_Request::_user_num_type arg)
  {
    msg_.user_num = std::move(arg);
    return Init_SetUserCoord_Request_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetUserCoord_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetUserCoord_Request>()
{
  return tl_ros2_interface::srv::builder::Init_SetUserCoord_Request_user_num();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetUserCoord_Response_message
{
public:
  explicit Init_SetUserCoord_Response_message(::tl_ros2_interface::srv::SetUserCoord_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetUserCoord_Response message(::tl_ros2_interface::srv::SetUserCoord_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetUserCoord_Response msg_;
};

class Init_SetUserCoord_Response_success
{
public:
  Init_SetUserCoord_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetUserCoord_Response_message success(::tl_ros2_interface::srv::SetUserCoord_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_SetUserCoord_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetUserCoord_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetUserCoord_Response>()
{
  return tl_ros2_interface::srv::builder::Init_SetUserCoord_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_USER_COORD__BUILDER_HPP_
