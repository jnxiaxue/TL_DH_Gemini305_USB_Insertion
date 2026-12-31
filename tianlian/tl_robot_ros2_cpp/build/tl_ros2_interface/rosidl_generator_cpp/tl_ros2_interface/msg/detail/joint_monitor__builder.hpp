// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/joint_monitor__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_JointMonitor_joint_voltage
{
public:
  explicit Init_JointMonitor_joint_voltage(::tl_ros2_interface::msg::JointMonitor & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::JointMonitor joint_voltage(::tl_ros2_interface::msg::JointMonitor::_joint_voltage_type arg)
  {
    msg_.joint_voltage = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::JointMonitor msg_;
};

class Init_JointMonitor_temperature
{
public:
  explicit Init_JointMonitor_temperature(::tl_ros2_interface::msg::JointMonitor & msg)
  : msg_(msg)
  {}
  Init_JointMonitor_joint_voltage temperature(::tl_ros2_interface::msg::JointMonitor::_temperature_type arg)
  {
    msg_.temperature = std::move(arg);
    return Init_JointMonitor_joint_voltage(msg_);
  }

private:
  ::tl_ros2_interface::msg::JointMonitor msg_;
};

class Init_JointMonitor_motor_current
{
public:
  explicit Init_JointMonitor_motor_current(::tl_ros2_interface::msg::JointMonitor & msg)
  : msg_(msg)
  {}
  Init_JointMonitor_temperature motor_current(::tl_ros2_interface::msg::JointMonitor::_motor_current_type arg)
  {
    msg_.motor_current = std::move(arg);
    return Init_JointMonitor_temperature(msg_);
  }

private:
  ::tl_ros2_interface::msg::JointMonitor msg_;
};

class Init_JointMonitor_header
{
public:
  Init_JointMonitor_header()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_JointMonitor_motor_current header(::tl_ros2_interface::msg::JointMonitor::_header_type arg)
  {
    msg_.header = std::move(arg);
    return Init_JointMonitor_motor_current(msg_);
  }

private:
  ::tl_ros2_interface::msg::JointMonitor msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::JointMonitor>()
{
  return tl_ros2_interface::msg::builder::Init_JointMonitor_header();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__BUILDER_HPP_
