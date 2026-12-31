// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/DragTrajectoryList.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_LIST__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_LIST__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/drag_trajectory_list__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{


}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::DragTrajectoryList_Request>()
{
  return ::tl_ros2_interface::srv::DragTrajectoryList_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_DragTrajectoryList_Response_trajectory_files
{
public:
  explicit Init_DragTrajectoryList_Response_trajectory_files(::tl_ros2_interface::srv::DragTrajectoryList_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::DragTrajectoryList_Response trajectory_files(::tl_ros2_interface::srv::DragTrajectoryList_Response::_trajectory_files_type arg)
  {
    msg_.trajectory_files = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryList_Response msg_;
};

class Init_DragTrajectoryList_Response_message
{
public:
  explicit Init_DragTrajectoryList_Response_message(::tl_ros2_interface::srv::DragTrajectoryList_Response & msg)
  : msg_(msg)
  {}
  Init_DragTrajectoryList_Response_trajectory_files message(::tl_ros2_interface::srv::DragTrajectoryList_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_DragTrajectoryList_Response_trajectory_files(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryList_Response msg_;
};

class Init_DragTrajectoryList_Response_success
{
public:
  Init_DragTrajectoryList_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_DragTrajectoryList_Response_message success(::tl_ros2_interface::srv::DragTrajectoryList_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_DragTrajectoryList_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::DragTrajectoryList_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::DragTrajectoryList_Response>()
{
  return tl_ros2_interface::srv::builder::Init_DragTrajectoryList_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_LIST__BUILDER_HPP_
