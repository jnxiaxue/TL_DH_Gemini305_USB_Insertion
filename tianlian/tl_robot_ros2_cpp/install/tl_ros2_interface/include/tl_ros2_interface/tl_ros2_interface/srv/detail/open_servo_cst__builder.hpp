// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/OpenServoCst.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/open_servo_cst__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_OpenServoCst_Request_disable_gravity_compensation
{
public:
  Init_OpenServoCst_Request_disable_gravity_compensation()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::OpenServoCst_Request disable_gravity_compensation(::tl_ros2_interface::srv::OpenServoCst_Request::_disable_gravity_compensation_type arg)
  {
    msg_.disable_gravity_compensation = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoCst_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::OpenServoCst_Request>()
{
  return tl_ros2_interface::srv::builder::Init_OpenServoCst_Request_disable_gravity_compensation();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_OpenServoCst_Response_message
{
public:
  explicit Init_OpenServoCst_Response_message(::tl_ros2_interface::srv::OpenServoCst_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::OpenServoCst_Response message(::tl_ros2_interface::srv::OpenServoCst_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoCst_Response msg_;
};

class Init_OpenServoCst_Response_success
{
public:
  Init_OpenServoCst_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_OpenServoCst_Response_message success(::tl_ros2_interface::srv::OpenServoCst_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_OpenServoCst_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::OpenServoCst_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::OpenServoCst_Response>()
{
  return tl_ros2_interface::srv::builder::Init_OpenServoCst_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__BUILDER_HPP_
