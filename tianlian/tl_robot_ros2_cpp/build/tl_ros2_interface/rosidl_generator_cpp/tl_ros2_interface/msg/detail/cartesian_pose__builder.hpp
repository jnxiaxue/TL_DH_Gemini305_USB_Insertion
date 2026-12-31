// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/CartesianPose.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__CARTESIAN_POSE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__CARTESIAN_POSE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/cartesian_pose__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_CartesianPose_arm_angle
{
public:
  explicit Init_CartesianPose_arm_angle(::tl_ros2_interface::msg::CartesianPose & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::CartesianPose arm_angle(::tl_ros2_interface::msg::CartesianPose::_arm_angle_type arg)
  {
    msg_.arm_angle = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::CartesianPose msg_;
};

class Init_CartesianPose_rpy
{
public:
  explicit Init_CartesianPose_rpy(::tl_ros2_interface::msg::CartesianPose & msg)
  : msg_(msg)
  {}
  Init_CartesianPose_arm_angle rpy(::tl_ros2_interface::msg::CartesianPose::_rpy_type arg)
  {
    msg_.rpy = std::move(arg);
    return Init_CartesianPose_arm_angle(msg_);
  }

private:
  ::tl_ros2_interface::msg::CartesianPose msg_;
};

class Init_CartesianPose_position
{
public:
  explicit Init_CartesianPose_position(::tl_ros2_interface::msg::CartesianPose & msg)
  : msg_(msg)
  {}
  Init_CartesianPose_rpy position(::tl_ros2_interface::msg::CartesianPose::_position_type arg)
  {
    msg_.position = std::move(arg);
    return Init_CartesianPose_rpy(msg_);
  }

private:
  ::tl_ros2_interface::msg::CartesianPose msg_;
};

class Init_CartesianPose_header
{
public:
  Init_CartesianPose_header()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CartesianPose_position header(::tl_ros2_interface::msg::CartesianPose::_header_type arg)
  {
    msg_.header = std::move(arg);
    return Init_CartesianPose_position(msg_);
  }

private:
  ::tl_ros2_interface::msg::CartesianPose msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::CartesianPose>()
{
  return tl_ros2_interface::msg::builder::Init_CartesianPose_header();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__CARTESIAN_POSE__BUILDER_HPP_
