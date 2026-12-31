// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/CoordTransform.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/coord_transform__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_CoordTransform_Request_reference_pos
{
public:
  explicit Init_CoordTransform_Request_reference_pos(::tl_ros2_interface::srv::CoordTransform_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::CoordTransform_Request reference_pos(::tl_ros2_interface::srv::CoordTransform_Request::_reference_pos_type arg)
  {
    msg_.reference_pos = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Request msg_;
};

class Init_CoordTransform_Request_origin_pos
{
public:
  explicit Init_CoordTransform_Request_origin_pos(::tl_ros2_interface::srv::CoordTransform_Request & msg)
  : msg_(msg)
  {}
  Init_CoordTransform_Request_reference_pos origin_pos(::tl_ros2_interface::srv::CoordTransform_Request::_origin_pos_type arg)
  {
    msg_.origin_pos = std::move(arg);
    return Init_CoordTransform_Request_reference_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Request msg_;
};

class Init_CoordTransform_Request_form
{
public:
  explicit Init_CoordTransform_Request_form(::tl_ros2_interface::srv::CoordTransform_Request & msg)
  : msg_(msg)
  {}
  Init_CoordTransform_Request_origin_pos form(::tl_ros2_interface::srv::CoordTransform_Request::_form_type arg)
  {
    msg_.form = std::move(arg);
    return Init_CoordTransform_Request_origin_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Request msg_;
};

class Init_CoordTransform_Request_target_coord
{
public:
  explicit Init_CoordTransform_Request_target_coord(::tl_ros2_interface::srv::CoordTransform_Request & msg)
  : msg_(msg)
  {}
  Init_CoordTransform_Request_form target_coord(::tl_ros2_interface::srv::CoordTransform_Request::_target_coord_type arg)
  {
    msg_.target_coord = std::move(arg);
    return Init_CoordTransform_Request_form(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Request msg_;
};

class Init_CoordTransform_Request_origin_coord
{
public:
  Init_CoordTransform_Request_origin_coord()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CoordTransform_Request_target_coord origin_coord(::tl_ros2_interface::srv::CoordTransform_Request::_origin_coord_type arg)
  {
    msg_.origin_coord = std::move(arg);
    return Init_CoordTransform_Request_target_coord(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Request msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::CoordTransform_Request>()
{
  return tl_ros2_interface::srv::builder::Init_CoordTransform_Request_origin_coord();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_CoordTransform_Response_target_pos
{
public:
  explicit Init_CoordTransform_Response_target_pos(::tl_ros2_interface::srv::CoordTransform_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::CoordTransform_Response target_pos(::tl_ros2_interface::srv::CoordTransform_Response::_target_pos_type arg)
  {
    msg_.target_pos = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Response msg_;
};

class Init_CoordTransform_Response_message
{
public:
  explicit Init_CoordTransform_Response_message(::tl_ros2_interface::srv::CoordTransform_Response & msg)
  : msg_(msg)
  {}
  Init_CoordTransform_Response_target_pos message(::tl_ros2_interface::srv::CoordTransform_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_CoordTransform_Response_target_pos(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Response msg_;
};

class Init_CoordTransform_Response_success
{
public:
  Init_CoordTransform_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_CoordTransform_Response_message success(::tl_ros2_interface::srv::CoordTransform_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_CoordTransform_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::CoordTransform_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::CoordTransform_Response>()
{
  return tl_ros2_interface::srv::builder::Init_CoordTransform_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__BUILDER_HPP_
