// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetCoordNum.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_COORD_NUM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_COORD_NUM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_coord_num__struct.hpp"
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
auto build<::tl_ros2_interface::srv::GetCoordNum_Request>()
{
  return ::tl_ros2_interface::srv::GetCoordNum_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetCoordNum_Response_user_num
{
public:
  explicit Init_GetCoordNum_Response_user_num(::tl_ros2_interface::srv::GetCoordNum_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetCoordNum_Response user_num(::tl_ros2_interface::srv::GetCoordNum_Response::_user_num_type arg)
  {
    msg_.user_num = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCoordNum_Response msg_;
};

class Init_GetCoordNum_Response_tool_num
{
public:
  explicit Init_GetCoordNum_Response_tool_num(::tl_ros2_interface::srv::GetCoordNum_Response & msg)
  : msg_(msg)
  {}
  Init_GetCoordNum_Response_user_num tool_num(::tl_ros2_interface::srv::GetCoordNum_Response::_tool_num_type arg)
  {
    msg_.tool_num = std::move(arg);
    return Init_GetCoordNum_Response_user_num(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCoordNum_Response msg_;
};

class Init_GetCoordNum_Response_message
{
public:
  explicit Init_GetCoordNum_Response_message(::tl_ros2_interface::srv::GetCoordNum_Response & msg)
  : msg_(msg)
  {}
  Init_GetCoordNum_Response_tool_num message(::tl_ros2_interface::srv::GetCoordNum_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetCoordNum_Response_tool_num(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCoordNum_Response msg_;
};

class Init_GetCoordNum_Response_success
{
public:
  Init_GetCoordNum_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetCoordNum_Response_message success(::tl_ros2_interface::srv::GetCoordNum_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetCoordNum_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCoordNum_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetCoordNum_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetCoordNum_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_COORD_NUM__BUILDER_HPP_
