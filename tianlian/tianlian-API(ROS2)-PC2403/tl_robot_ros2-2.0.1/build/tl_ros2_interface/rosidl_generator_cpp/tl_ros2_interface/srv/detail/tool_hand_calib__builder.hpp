// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/ToolHandCalib.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__TOOL_HAND_CALIB__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__TOOL_HAND_CALIB__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/tool_hand_calib__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_ToolHandCalib_Request_point_num
{
public:
  explicit Init_ToolHandCalib_Request_point_num(::tl_ros2_interface::srv::ToolHandCalib_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::ToolHandCalib_Request point_num(::tl_ros2_interface::srv::ToolHandCalib_Request::_point_num_type arg)
  {
    msg_.point_num = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::ToolHandCalib_Request msg_;
};

class Init_ToolHandCalib_Request_tool_num
{
public:
  Init_ToolHandCalib_Request_tool_num()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ToolHandCalib_Request_point_num tool_num(::tl_ros2_interface::srv::ToolHandCalib_Request::_tool_num_type arg)
  {
    msg_.tool_num = std::move(arg);
    return Init_ToolHandCalib_Request_point_num(msg_);
  }

private:
  ::tl_ros2_interface::srv::ToolHandCalib_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::ToolHandCalib_Request>()
{
  return tl_ros2_interface::srv::builder::Init_ToolHandCalib_Request_tool_num();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_ToolHandCalib_Response_message
{
public:
  explicit Init_ToolHandCalib_Response_message(::tl_ros2_interface::srv::ToolHandCalib_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::ToolHandCalib_Response message(::tl_ros2_interface::srv::ToolHandCalib_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::ToolHandCalib_Response msg_;
};

class Init_ToolHandCalib_Response_success
{
public:
  Init_ToolHandCalib_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ToolHandCalib_Response_message success(::tl_ros2_interface::srv::ToolHandCalib_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_ToolHandCalib_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::ToolHandCalib_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::ToolHandCalib_Response>()
{
  return tl_ros2_interface::srv::builder::Init_ToolHandCalib_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__TOOL_HAND_CALIB__BUILDER_HPP_
