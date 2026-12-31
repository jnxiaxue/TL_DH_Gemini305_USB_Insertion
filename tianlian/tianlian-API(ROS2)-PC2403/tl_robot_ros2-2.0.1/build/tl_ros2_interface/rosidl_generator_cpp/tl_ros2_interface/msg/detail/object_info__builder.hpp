// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ObjectInfo.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/object_info__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ObjectInfo_pos
{
public:
  explicit Init_ObjectInfo_pos(::tl_ros2_interface::msg::ObjectInfo & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ObjectInfo pos(::tl_ros2_interface::msg::ObjectInfo::_pos_type arg)
  {
    msg_.pos = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ObjectInfo msg_;
};

class Init_ObjectInfo_type
{
public:
  Init_ObjectInfo_type()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ObjectInfo_pos type(::tl_ros2_interface::msg::ObjectInfo::_type_type arg)
  {
    msg_.type = std::move(arg);
    return Init_ObjectInfo_pos(msg_);
  }

private:
  ::tl_ros2_interface::msg::ObjectInfo msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ObjectInfo>()
{
  return tl_ros2_interface::msg::builder::Init_ObjectInfo_type();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__BUILDER_HPP_
