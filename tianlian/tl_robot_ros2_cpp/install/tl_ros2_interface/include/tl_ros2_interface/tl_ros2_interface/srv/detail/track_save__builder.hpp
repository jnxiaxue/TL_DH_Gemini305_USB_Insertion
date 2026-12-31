// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/TrackSave.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__TRACK_SAVE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__TRACK_SAVE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/track_save__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_TrackSave_Request_traj_name
{
public:
  Init_TrackSave_Request_traj_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::TrackSave_Request traj_name(::tl_ros2_interface::srv::TrackSave_Request::_traj_name_type arg)
  {
    msg_.traj_name = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::TrackSave_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::TrackSave_Request>()
{
  return tl_ros2_interface::srv::builder::Init_TrackSave_Request_traj_name();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_TrackSave_Response_message
{
public:
  explicit Init_TrackSave_Response_message(::tl_ros2_interface::srv::TrackSave_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::TrackSave_Response message(::tl_ros2_interface::srv::TrackSave_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::TrackSave_Response msg_;
};

class Init_TrackSave_Response_success
{
public:
  Init_TrackSave_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_TrackSave_Response_message success(::tl_ros2_interface::srv::TrackSave_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_TrackSave_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::TrackSave_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::TrackSave_Response>()
{
  return tl_ros2_interface::srv::builder::Init_TrackSave_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__TRACK_SAVE__BUILDER_HPP_
