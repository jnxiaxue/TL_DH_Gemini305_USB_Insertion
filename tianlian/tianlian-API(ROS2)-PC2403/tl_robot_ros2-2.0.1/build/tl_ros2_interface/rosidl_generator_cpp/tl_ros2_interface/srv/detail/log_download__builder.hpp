// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/LogDownload.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/log_download__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_LogDownload_Request_directory_path
{
public:
  explicit Init_LogDownload_Request_directory_path(::tl_ros2_interface::srv::LogDownload_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::LogDownload_Request directory_path(::tl_ros2_interface::srv::LogDownload_Request::_directory_path_type arg)
  {
    msg_.directory_path = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::LogDownload_Request msg_;
};

class Init_LogDownload_Request_count
{
public:
  Init_LogDownload_Request_count()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_LogDownload_Request_directory_path count(::tl_ros2_interface::srv::LogDownload_Request::_count_type arg)
  {
    msg_.count = std::move(arg);
    return Init_LogDownload_Request_directory_path(msg_);
  }

private:
  ::tl_ros2_interface::srv::LogDownload_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::LogDownload_Request>()
{
  return tl_ros2_interface::srv::builder::Init_LogDownload_Request_count();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_LogDownload_Response_message
{
public:
  explicit Init_LogDownload_Response_message(::tl_ros2_interface::srv::LogDownload_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::LogDownload_Response message(::tl_ros2_interface::srv::LogDownload_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::LogDownload_Response msg_;
};

class Init_LogDownload_Response_success
{
public:
  Init_LogDownload_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_LogDownload_Response_message success(::tl_ros2_interface::srv::LogDownload_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_LogDownload_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::LogDownload_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::LogDownload_Response>()
{
  return tl_ros2_interface::srv::builder::Init_LogDownload_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__BUILDER_HPP_
