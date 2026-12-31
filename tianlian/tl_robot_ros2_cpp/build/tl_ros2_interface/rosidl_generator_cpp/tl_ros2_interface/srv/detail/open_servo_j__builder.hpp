// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/OpenServoJ.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/open_servo_j__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_OpenServoJ_Request_jmax
{
public:
  explicit Init_OpenServoJ_Request_jmax(::tl_ros2_interface::srv::OpenServoJ_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::OpenServoJ_Request jmax(::tl_ros2_interface::srv::OpenServoJ_Request::_jmax_type arg)
  {
    msg_.jmax = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoJ_Request msg_;
};

class Init_OpenServoJ_Request_amax
{
public:
  explicit Init_OpenServoJ_Request_amax(::tl_ros2_interface::srv::OpenServoJ_Request & msg)
  : msg_(msg)
  {}
  Init_OpenServoJ_Request_jmax amax(::tl_ros2_interface::srv::OpenServoJ_Request::_amax_type arg)
  {
    msg_.amax = std::move(arg);
    return Init_OpenServoJ_Request_jmax(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoJ_Request msg_;
};

class Init_OpenServoJ_Request_vmax
{
public:
  Init_OpenServoJ_Request_vmax()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_OpenServoJ_Request_amax vmax(::tl_ros2_interface::srv::OpenServoJ_Request::_vmax_type arg)
  {
    msg_.vmax = std::move(arg);
    return Init_OpenServoJ_Request_amax(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoJ_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::OpenServoJ_Request>()
{
  return tl_ros2_interface::srv::builder::Init_OpenServoJ_Request_vmax();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_OpenServoJ_Response_message
{
public:
  explicit Init_OpenServoJ_Response_message(::tl_ros2_interface::srv::OpenServoJ_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::OpenServoJ_Response message(::tl_ros2_interface::srv::OpenServoJ_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoJ_Response msg_;
};

class Init_OpenServoJ_Response_success
{
public:
  Init_OpenServoJ_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_OpenServoJ_Response_message success(::tl_ros2_interface::srv::OpenServoJ_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_OpenServoJ_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoJ_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::OpenServoJ_Response>()
{
  return tl_ros2_interface::srv::builder::Init_OpenServoJ_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__BUILDER_HPP_
