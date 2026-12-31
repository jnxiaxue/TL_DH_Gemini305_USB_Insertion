// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetRobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_robot_joint_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetRobotJointParam_Request_id
{
public:
  Init_GetRobotJointParam_Request_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::GetRobotJointParam_Request id(::tl_ros2_interface::srv::GetRobotJointParam_Request::_id_type arg)
  {
    msg_.id = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotJointParam_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetRobotJointParam_Request>()
{
  return tl_ros2_interface::srv::builder::Init_GetRobotJointParam_Request_id();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetRobotJointParam_Response_param
{
public:
  explicit Init_GetRobotJointParam_Response_param(::tl_ros2_interface::srv::GetRobotJointParam_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetRobotJointParam_Response param(::tl_ros2_interface::srv::GetRobotJointParam_Response::_param_type arg)
  {
    msg_.param = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotJointParam_Response msg_;
};

class Init_GetRobotJointParam_Response_message
{
public:
  explicit Init_GetRobotJointParam_Response_message(::tl_ros2_interface::srv::GetRobotJointParam_Response & msg)
  : msg_(msg)
  {}
  Init_GetRobotJointParam_Response_param message(::tl_ros2_interface::srv::GetRobotJointParam_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetRobotJointParam_Response_param(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotJointParam_Response msg_;
};

class Init_GetRobotJointParam_Response_success
{
public:
  Init_GetRobotJointParam_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetRobotJointParam_Response_message success(::tl_ros2_interface::srv::GetRobotJointParam_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetRobotJointParam_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetRobotJointParam_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetRobotJointParam_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetRobotJointParam_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__BUILDER_HPP_
