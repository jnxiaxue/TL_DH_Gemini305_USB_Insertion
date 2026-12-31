// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/SetAxisZeroPos.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_AXIS_ZERO_POS__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_AXIS_ZERO_POS__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/set_axis_zero_pos__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetAxisZeroPos_Request_axis
{
public:
  Init_SetAxisZeroPos_Request_axis()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::SetAxisZeroPos_Request axis(::tl_ros2_interface::srv::SetAxisZeroPos_Request::_axis_type arg)
  {
    msg_.axis = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetAxisZeroPos_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetAxisZeroPos_Request>()
{
  return tl_ros2_interface::srv::builder::Init_SetAxisZeroPos_Request_axis();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_SetAxisZeroPos_Response_message
{
public:
  explicit Init_SetAxisZeroPos_Response_message(::tl_ros2_interface::srv::SetAxisZeroPos_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::SetAxisZeroPos_Response message(::tl_ros2_interface::srv::SetAxisZeroPos_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetAxisZeroPos_Response msg_;
};

class Init_SetAxisZeroPos_Response_success
{
public:
  Init_SetAxisZeroPos_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_SetAxisZeroPos_Response_message success(::tl_ros2_interface::srv::SetAxisZeroPos_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_SetAxisZeroPos_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::SetAxisZeroPos_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::SetAxisZeroPos_Response>()
{
  return tl_ros2_interface::srv::builder::Init_SetAxisZeroPos_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_AXIS_ZERO_POS__BUILDER_HPP_
