// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetRobotState.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_robot_state__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetRobotState_Request_optional
{
public:
  explicit Init_GetRobotState_Request_optional(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetRobotState_Request optional(::tl_ros2_interface::srv::GetRobotState_Request::_optional_type arg)
  {
    msg_.optional = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_io_port
{
public:
  explicit Init_GetRobotState_Request_io_port(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_optional io_port(::tl_ros2_interface::srv::GetRobotState_Request::_io_port_type arg)
  {
    msg_.io_port = std::move(arg);
    return Init_GetRobotState_Request_optional(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_pos_sum
{
public:
  explicit Init_GetRobotState_Request_pos_sum(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_io_port pos_sum(::tl_ros2_interface::srv::GetRobotState_Request::_pos_sum_type arg)
  {
    msg_.pos_sum = std::move(arg);
    return Init_GetRobotState_Request_io_port(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_detail_motion_pos
{
public:
  explicit Init_GetRobotState_Request_detail_motion_pos(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_pos_sum detail_motion_pos(::tl_ros2_interface::srv::GetRobotState_Request::_detail_motion_pos_type arg)
  {
    msg_.detail_motion_pos = std::move(arg);
    return Init_GetRobotState_Request_pos_sum(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_position
{
public:
  explicit Init_GetRobotState_Request_position(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_detail_motion_pos position(::tl_ros2_interface::srv::GetRobotState_Request::_position_type arg)
  {
    msg_.position = std::move(arg);
    return Init_GetRobotState_Request_detail_motion_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_io_state
{
public:
  explicit Init_GetRobotState_Request_io_state(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_position io_state(::tl_ros2_interface::srv::GetRobotState_Request::_io_state_type arg)
  {
    msg_.io_state = std::move(arg);
    return Init_GetRobotState_Request_position(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_interval
{
public:
  explicit Init_GetRobotState_Request_interval(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_io_state interval(::tl_ros2_interface::srv::GetRobotState_Request::_interval_type arg)
  {
    msg_.interval = std::move(arg);
    return Init_GetRobotState_Request_io_state(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_mode
{
public:
  explicit Init_GetRobotState_Request_mode(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_interval mode(::tl_ros2_interface::srv::GetRobotState_Request::_mode_type arg)
  {
    msg_.mode = std::move(arg);
    return Init_GetRobotState_Request_interval(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_stop
{
public:
  explicit Init_GetRobotState_Request_stop(::tl_ros2_interface::srv::GetRobotState_Request & msg)
  : msg_(msg)
  {}
  Init_GetRobotState_Request_mode stop(::tl_ros2_interface::srv::GetRobotState_Request::_stop_type arg)
  {
    msg_.stop = std::move(arg);
    return Init_GetRobotState_Request_mode(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

class Init_GetRobotState_Request_channel
{
public:
  Init_GetRobotState_Request_channel()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetRobotState_Request_stop channel(::tl_ros2_interface::srv::GetRobotState_Request::_channel_type arg)
  {
    msg_.channel = std::move(arg);
    return Init_GetRobotState_Request_stop(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetRobotState_Request>()
{
  return tl_ros2_interface::srv::builder::Init_GetRobotState_Request_channel();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetRobotState_Response_message
{
public:
  explicit Init_GetRobotState_Response_message(::tl_ros2_interface::srv::GetRobotState_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetRobotState_Response message(::tl_ros2_interface::srv::GetRobotState_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Response msg_;
};

class Init_GetRobotState_Response_success
{
public:
  Init_GetRobotState_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetRobotState_Response_message success(::tl_ros2_interface::srv::GetRobotState_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetRobotState_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotState_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetRobotState_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetRobotState_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__BUILDER_HPP_
