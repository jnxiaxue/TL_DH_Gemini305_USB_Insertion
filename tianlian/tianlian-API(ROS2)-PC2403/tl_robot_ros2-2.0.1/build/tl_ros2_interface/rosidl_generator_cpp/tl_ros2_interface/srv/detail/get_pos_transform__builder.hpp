// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetPosTransform.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_TRANSFORM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_TRANSFORM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_pos_transform__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetPosTransform_Request_input
{
public:
  Init_GetPosTransform_Request_input()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::srv::GetPosTransform_Request input(::tl_ros2_interface::srv::GetPosTransform_Request::_input_type arg)
  {
    msg_.input = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosTransform_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetPosTransform_Request>()
{
  return tl_ros2_interface::srv::builder::Init_GetPosTransform_Request_input();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetPosTransform_Response_output
{
public:
  explicit Init_GetPosTransform_Response_output(::tl_ros2_interface::srv::GetPosTransform_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetPosTransform_Response output(::tl_ros2_interface::srv::GetPosTransform_Response::_output_type arg)
  {
    msg_.output = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosTransform_Response msg_;
};

class Init_GetPosTransform_Response_message
{
public:
  explicit Init_GetPosTransform_Response_message(::tl_ros2_interface::srv::GetPosTransform_Response & msg)
  : msg_(msg)
  {}
  Init_GetPosTransform_Response_output message(::tl_ros2_interface::srv::GetPosTransform_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetPosTransform_Response_output(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosTransform_Response msg_;
};

class Init_GetPosTransform_Response_success
{
public:
  Init_GetPosTransform_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetPosTransform_Response_message success(::tl_ros2_interface::srv::GetPosTransform_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetPosTransform_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetPosTransform_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetPosTransform_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetPosTransform_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_TRANSFORM__BUILDER_HPP_
