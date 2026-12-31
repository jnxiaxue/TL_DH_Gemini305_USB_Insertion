// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/SetCoordNum.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_COORD_NUM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_COORD_NUM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/set_coord_num__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetCoordNum_Request_user_num
{
public:
  explicit Init_SetCoordNum_Request_user_num(::tl_ros2_interface::srv::SetCoordNum_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetCoordNum_Request user_num(::tl_ros2_interface::srv::SetCoordNum_Request::_user_num_type arg)
  {
    msg_.user_num = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetCoordNum_Request msg_;
};

class Init_SetCoordNum_Request_tool_num
{
public:
  Init_SetCoordNum_Request_tool_num()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetCoordNum_Request_user_num tool_num(::tl_ros2_interface::srv::SetCoordNum_Request::_tool_num_type arg)
  {
    msg_.tool_num = std::move(arg);
    return Init_SetCoordNum_Request_user_num(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetCoordNum_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetCoordNum_Request>()
{
  return tl_ros2_interface::srv::builder::Init_SetCoordNum_Request_tool_num();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetCoordNum_Response_message
{
public:
  explicit Init_SetCoordNum_Response_message(::tl_ros2_interface::srv::SetCoordNum_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetCoordNum_Response message(::tl_ros2_interface::srv::SetCoordNum_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetCoordNum_Response msg_;
};

class Init_SetCoordNum_Response_success
{
public:
  Init_SetCoordNum_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetCoordNum_Response_message success(::tl_ros2_interface::srv::SetCoordNum_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_SetCoordNum_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetCoordNum_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetCoordNum_Response>()
{
  return tl_ros2_interface::srv::builder::Init_SetCoordNum_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_COORD_NUM__BUILDER_HPP_
