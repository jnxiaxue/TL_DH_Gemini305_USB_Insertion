// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ServolMove.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/servol_move__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ServolMove_coord
{
public:
  explicit Init_ServolMove_coord(::tl_ros2_interface::msg::ServolMove & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ServolMove coord(::tl_ros2_interface::msg::ServolMove::_coord_type arg)
  {
    msg_.coord = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ServolMove msg_;
};

class Init_ServolMove_step_size
{
public:
  explicit Init_ServolMove_step_size(::tl_ros2_interface::msg::ServolMove & msg)
  : msg_(msg)
  {}
  Init_ServolMove_coord step_size(::tl_ros2_interface::msg::ServolMove::_step_size_type arg)
  {
    msg_.step_size = std::move(arg);
    return Init_ServolMove_coord(msg_);
  }

private:
  ::tl_ros2_interface::msg::ServolMove msg_;
};

class Init_ServolMove_target_pose
{
public:
  Init_ServolMove_target_pose()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ServolMove_step_size target_pose(::tl_ros2_interface::msg::ServolMove::_target_pose_type arg)
  {
    msg_.target_pose = std::move(arg);
    return Init_ServolMove_step_size(msg_);
  }

private:
  ::tl_ros2_interface::msg::ServolMove msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ServolMove>()
{
  return tl_ros2_interface::msg::builder::Init_ServolMove_target_pose();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__BUILDER_HPP_
