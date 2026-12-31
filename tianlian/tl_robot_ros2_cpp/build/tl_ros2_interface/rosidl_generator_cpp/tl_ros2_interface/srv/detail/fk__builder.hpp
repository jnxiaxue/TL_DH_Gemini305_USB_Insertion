// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/Fk.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__FK__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__FK__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/fk__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_Fk_Request_joints
{
public:
  explicit Init_Fk_Request_joints(::tl_ros2_interface::srv::Fk_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::Fk_Request joints(::tl_ros2_interface::srv::Fk_Request::_joints_type arg)
  {
    msg_.joints = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::Fk_Request msg_;
};

class Init_Fk_Request_frame
{
public:
  Init_Fk_Request_frame()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_Fk_Request_joints frame(::tl_ros2_interface::srv::Fk_Request::_frame_type arg)
  {
    msg_.frame = std::move(arg);
    return Init_Fk_Request_joints(msg_);
  }

private:
  ::tl_ros2_interface::srv::Fk_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::Fk_Request>()
{
  return tl_ros2_interface::srv::builder::Init_Fk_Request_frame();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_Fk_Response_pose
{
public:
  explicit Init_Fk_Response_pose(::tl_ros2_interface::srv::Fk_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::Fk_Response pose(::tl_ros2_interface::srv::Fk_Response::_pose_type arg)
  {
    msg_.pose = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::Fk_Response msg_;
};

class Init_Fk_Response_message
{
public:
  explicit Init_Fk_Response_message(::tl_ros2_interface::srv::Fk_Response & msg)
  : msg_(msg)
  {}
  Init_Fk_Response_pose message(::tl_ros2_interface::srv::Fk_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_Fk_Response_pose(msg_);
  }

private:
  ::tl_ros2_interface::srv::Fk_Response msg_;
};

class Init_Fk_Response_status
{
public:
  Init_Fk_Response_status()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_Fk_Response_message status(::tl_ros2_interface::srv::Fk_Response::_status_type arg)
  {
    msg_.status = std::move(arg);
    return Init_Fk_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::Fk_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::Fk_Response>()
{
  return tl_ros2_interface::srv::builder::Init_Fk_Response_status();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__FK__BUILDER_HPP_
