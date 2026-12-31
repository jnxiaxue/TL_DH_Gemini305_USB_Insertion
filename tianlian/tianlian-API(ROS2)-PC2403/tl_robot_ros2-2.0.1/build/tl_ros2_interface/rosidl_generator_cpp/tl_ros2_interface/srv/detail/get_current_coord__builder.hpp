// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetCurrentCoord.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_COORD__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_COORD__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_current_coord__struct.hpp"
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
auto build<::tl_ros2_interface::srv::GetCurrentCoord_Request>()
{
  return ::tl_ros2_interface::srv::GetCurrentCoord_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetCurrentCoord_Response_coord
{
public:
  explicit Init_GetCurrentCoord_Response_coord(::tl_ros2_interface::srv::GetCurrentCoord_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetCurrentCoord_Response coord(::tl_ros2_interface::srv::GetCurrentCoord_Response::_coord_type arg)
  {
    msg_.coord = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentCoord_Response msg_;
};

class Init_GetCurrentCoord_Response_message
{
public:
  explicit Init_GetCurrentCoord_Response_message(::tl_ros2_interface::srv::GetCurrentCoord_Response & msg)
  : msg_(msg)
  {}
  Init_GetCurrentCoord_Response_coord message(::tl_ros2_interface::srv::GetCurrentCoord_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetCurrentCoord_Response_coord(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentCoord_Response msg_;
};

class Init_GetCurrentCoord_Response_success
{
public:
  Init_GetCurrentCoord_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetCurrentCoord_Response_message success(::tl_ros2_interface::srv::GetCurrentCoord_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetCurrentCoord_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetCurrentCoord_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetCurrentCoord_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetCurrentCoord_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_COORD__BUILDER_HPP_
