// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ArmStatus.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ARM_STATUS__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ARM_STATUS__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/arm_status__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ArmStatus_run_state
{
public:
  explicit Init_ArmStatus_run_state(::tl_ros2_interface::msg::ArmStatus & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ArmStatus run_state(::tl_ros2_interface::msg::ArmStatus::_run_state_type arg)
  {
    msg_.run_state = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ArmStatus msg_;
};

class Init_ArmStatus_stamp
{
public:
  Init_ArmStatus_stamp()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ArmStatus_run_state stamp(::tl_ros2_interface::msg::ArmStatus::_stamp_type arg)
  {
    msg_.stamp = std::move(arg);
    return Init_ArmStatus_run_state(msg_);
  }

private:
  ::tl_ros2_interface::msg::ArmStatus msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ArmStatus>()
{
  return tl_ros2_interface::msg::builder::Init_ArmStatus_stamp();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ARM_STATUS__BUILDER_HPP_
