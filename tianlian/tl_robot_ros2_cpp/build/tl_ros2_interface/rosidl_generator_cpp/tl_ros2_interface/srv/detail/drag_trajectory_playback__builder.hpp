// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/DragTrajectoryPlayback.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_PLAYBACK__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_PLAYBACK__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/drag_trajectory_playback__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_DragTrajectoryPlayback_Request_velocity
{
public:
  explicit Init_DragTrajectoryPlayback_Request_velocity(::tl_ros2_interface::srv::DragTrajectoryPlayback_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::DragTrajectoryPlayback_Request velocity(::tl_ros2_interface::srv::DragTrajectoryPlayback_Request::_velocity_type arg)
  {
    msg_.velocity = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryPlayback_Request msg_;
};

class Init_DragTrajectoryPlayback_Request_trajectory_name
{
public:
  Init_DragTrajectoryPlayback_Request_trajectory_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_DragTrajectoryPlayback_Request_velocity trajectory_name(::tl_ros2_interface::srv::DragTrajectoryPlayback_Request::_trajectory_name_type arg)
  {
    msg_.trajectory_name = std::move(arg);
    return Init_DragTrajectoryPlayback_Request_velocity(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryPlayback_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::DragTrajectoryPlayback_Request>()
{
  return tl_ros2_interface::srv::builder::Init_DragTrajectoryPlayback_Request_trajectory_name();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_DragTrajectoryPlayback_Response_message
{
public:
  explicit Init_DragTrajectoryPlayback_Response_message(::tl_ros2_interface::srv::DragTrajectoryPlayback_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::DragTrajectoryPlayback_Response message(::tl_ros2_interface::srv::DragTrajectoryPlayback_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryPlayback_Response msg_;
};

class Init_DragTrajectoryPlayback_Response_success
{
public:
  Init_DragTrajectoryPlayback_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_DragTrajectoryPlayback_Response_message success(::tl_ros2_interface::srv::DragTrajectoryPlayback_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_DragTrajectoryPlayback_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryPlayback_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::DragTrajectoryPlayback_Response>()
{
  return tl_ros2_interface::srv::builder::Init_DragTrajectoryPlayback_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_PLAYBACK__BUILDER_HPP_
