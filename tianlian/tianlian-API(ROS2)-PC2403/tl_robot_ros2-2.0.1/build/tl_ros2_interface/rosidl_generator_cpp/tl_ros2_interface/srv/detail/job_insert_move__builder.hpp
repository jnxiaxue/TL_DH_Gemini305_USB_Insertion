// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/JobInsertMove.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__JOB_INSERT_MOVE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__JOB_INSERT_MOVE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/job_insert_move__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_JobInsertMove_Request_cmd
{
public:
  explicit Init_JobInsertMove_Request_cmd(::tl_ros2_interface::srv::JobInsertMove_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::JobInsertMove_Request cmd(::tl_ros2_interface::srv::JobInsertMove_Request::_cmd_type arg)
  {
    msg_.cmd = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::JobInsertMove_Request msg_;
};

class Init_JobInsertMove_Request_line
{
public:
  Init_JobInsertMove_Request_line()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_JobInsertMove_Request_cmd line(::tl_ros2_interface::srv::JobInsertMove_Request::_line_type arg)
  {
    msg_.line = std::move(arg);
    return Init_JobInsertMove_Request_cmd(msg_);
  }

private:
  ::tl_ros2_interface::srv::JobInsertMove_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::JobInsertMove_Request>()
{
  return tl_ros2_interface::srv::builder::Init_JobInsertMove_Request_line();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_JobInsertMove_Response_message
{
public:
  explicit Init_JobInsertMove_Response_message(::tl_ros2_interface::srv::JobInsertMove_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::JobInsertMove_Response message(::tl_ros2_interface::srv::JobInsertMove_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::JobInsertMove_Response msg_;
};

class Init_JobInsertMove_Response_success
{
public:
  Init_JobInsertMove_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_JobInsertMove_Response_message success(::tl_ros2_interface::srv::JobInsertMove_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_JobInsertMove_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::JobInsertMove_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::JobInsertMove_Response>()
{
  return tl_ros2_interface::srv::builder::Init_JobInsertMove_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__JOB_INSERT_MOVE__BUILDER_HPP_
