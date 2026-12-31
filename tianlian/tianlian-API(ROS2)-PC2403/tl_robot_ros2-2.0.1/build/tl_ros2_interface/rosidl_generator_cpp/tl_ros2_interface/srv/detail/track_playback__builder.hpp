// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/TrackPlayback.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__TRACK_PLAYBACK__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__TRACK_PLAYBACK__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/track_playback__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_TrackPlayback_Request_vel
{
public:
  Init_TrackPlayback_Request_vel()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::TrackPlayback_Request vel(::tl_ros2_interface::srv::TrackPlayback_Request::_vel_type arg)
  {
    msg_.vel = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::TrackPlayback_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::TrackPlayback_Request>()
{
  return tl_ros2_interface::srv::builder::Init_TrackPlayback_Request_vel();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_TrackPlayback_Response_message
{
public:
  explicit Init_TrackPlayback_Response_message(::tl_ros2_interface::srv::TrackPlayback_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::TrackPlayback_Response message(::tl_ros2_interface::srv::TrackPlayback_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::TrackPlayback_Response msg_;
};

class Init_TrackPlayback_Response_success
{
public:
  Init_TrackPlayback_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_TrackPlayback_Response_message success(::tl_ros2_interface::srv::TrackPlayback_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_TrackPlayback_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::TrackPlayback_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::TrackPlayback_Response>()
{
  return tl_ros2_interface::srv::builder::Init_TrackPlayback_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__TRACK_PLAYBACK__BUILDER_HPP_
