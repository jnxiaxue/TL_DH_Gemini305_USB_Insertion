// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/DragTrajectoryDelete.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_DELETE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_DELETE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/drag_trajectory_delete__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_DragTrajectoryDelete_Request_trajectory_name
{
public:
  Init_DragTrajectoryDelete_Request_trajectory_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::DragTrajectoryDelete_Request trajectory_name(::tl_ros2_interface::srv::DragTrajectoryDelete_Request::_trajectory_name_type arg)
  {
    msg_.trajectory_name = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryDelete_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::DragTrajectoryDelete_Request>()
{
  return tl_ros2_interface::srv::builder::Init_DragTrajectoryDelete_Request_trajectory_name();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_DragTrajectoryDelete_Response_message
{
public:
  explicit Init_DragTrajectoryDelete_Response_message(::tl_ros2_interface::srv::DragTrajectoryDelete_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::DragTrajectoryDelete_Response message(::tl_ros2_interface::srv::DragTrajectoryDelete_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryDelete_Response msg_;
};

class Init_DragTrajectoryDelete_Response_success
{
public:
  Init_DragTrajectoryDelete_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_DragTrajectoryDelete_Response_message success(::tl_ros2_interface::srv::DragTrajectoryDelete_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_DragTrajectoryDelete_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryDelete_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::DragTrajectoryDelete_Response>()
{
  return tl_ros2_interface::srv::builder::Init_DragTrajectoryDelete_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_DELETE__BUILDER_HPP_
