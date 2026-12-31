// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_RobotDHParam_mounting_angle
{
public:
  explicit Init_RobotDHParam_mounting_angle(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::RobotDHParam mounting_angle(::tl_ros2_interface::msg::RobotDHParam::_mounting_angle_type arg)
  {
    msg_.mounting_angle = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_euler_angle
{
public:
  explicit Init_RobotDHParam_euler_angle(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_mounting_angle euler_angle(::tl_ros2_interface::msg::RobotDHParam::_euler_angle_type arg)
  {
    msg_.euler_angle = std::move(arg);
    return Init_RobotDHParam_mounting_angle(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_d
{
public:
  explicit Init_RobotDHParam_d(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_euler_angle d(::tl_ros2_interface::msg::RobotDHParam::_d_type arg)
  {
    msg_.d = std::move(arg);
    return Init_RobotDHParam_euler_angle(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_theta
{
public:
  explicit Init_RobotDHParam_theta(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_d theta(::tl_ros2_interface::msg::RobotDHParam::_theta_type arg)
  {
    msg_.theta = std::move(arg);
    return Init_RobotDHParam_d(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_a
{
public:
  explicit Init_RobotDHParam_a(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_theta a(::tl_ros2_interface::msg::RobotDHParam::_a_type arg)
  {
    msg_.a = std::move(arg);
    return Init_RobotDHParam_theta(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_alpha
{
public:
  Init_RobotDHParam_alpha()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RobotDHParam_a alpha(::tl_ros2_interface::msg::RobotDHParam::_alpha_type arg)
  {
    msg_.alpha = std::move(arg);
    return Init_RobotDHParam_a(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::RobotDHParam>()
{
  return tl_ros2_interface::msg::builder::Init_RobotDHParam_alpha();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__BUILDER_HPP_
