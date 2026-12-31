// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/ToolParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/tool_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_ToolParam_payload_mass_center_z
{
public:
  explicit Init_ToolParam_payload_mass_center_z(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::ToolParam payload_mass_center_z(::tl_ros2_interface::msg::ToolParam::_payload_mass_center_z_type arg)
  {
    msg_.payload_mass_center_z = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_payload_mass_center_y
{
public:
  explicit Init_ToolParam_payload_mass_center_y(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_payload_mass_center_z payload_mass_center_y(::tl_ros2_interface::msg::ToolParam::_payload_mass_center_y_type arg)
  {
    msg_.payload_mass_center_y = std::move(arg);
    return Init_ToolParam_payload_mass_center_z(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_payload_mass_center_x
{
public:
  explicit Init_ToolParam_payload_mass_center_x(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_payload_mass_center_y payload_mass_center_x(::tl_ros2_interface::msg::ToolParam::_payload_mass_center_x_type arg)
  {
    msg_.payload_mass_center_x = std::move(arg);
    return Init_ToolParam_payload_mass_center_y(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_payload_inertia
{
public:
  explicit Init_ToolParam_payload_inertia(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_payload_mass_center_x payload_inertia(::tl_ros2_interface::msg::ToolParam::_payload_inertia_type arg)
  {
    msg_.payload_inertia = std::move(arg);
    return Init_ToolParam_payload_mass_center_x(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_payload_mass
{
public:
  explicit Init_ToolParam_payload_mass(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_payload_inertia payload_mass(::tl_ros2_interface::msg::ToolParam::_payload_mass_type arg)
  {
    msg_.payload_mass = std::move(arg);
    return Init_ToolParam_payload_inertia(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_c
{
public:
  explicit Init_ToolParam_c(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_payload_mass c(::tl_ros2_interface::msg::ToolParam::_c_type arg)
  {
    msg_.c = std::move(arg);
    return Init_ToolParam_payload_mass(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_b
{
public:
  explicit Init_ToolParam_b(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_c b(::tl_ros2_interface::msg::ToolParam::_b_type arg)
  {
    msg_.b = std::move(arg);
    return Init_ToolParam_c(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_a
{
public:
  explicit Init_ToolParam_a(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_b a(::tl_ros2_interface::msg::ToolParam::_a_type arg)
  {
    msg_.a = std::move(arg);
    return Init_ToolParam_b(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_z
{
public:
  explicit Init_ToolParam_z(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_a z(::tl_ros2_interface::msg::ToolParam::_z_type arg)
  {
    msg_.z = std::move(arg);
    return Init_ToolParam_a(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_y
{
public:
  explicit Init_ToolParam_y(::tl_ros2_interface::msg::ToolParam & msg)
  : msg_(msg)
  {}
  Init_ToolParam_z y(::tl_ros2_interface::msg::ToolParam::_y_type arg)
  {
    msg_.y = std::move(arg);
    return Init_ToolParam_z(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

class Init_ToolParam_x
{
public:
  Init_ToolParam_x()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_ToolParam_y x(::tl_ros2_interface::msg::ToolParam::_x_type arg)
  {
    msg_.x = std::move(arg);
    return Init_ToolParam_y(msg_);
  }

private:
  ::tl_ros2_interface::msg::ToolParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::ToolParam>()
{
  return tl_ros2_interface::msg::builder::Init_ToolParam_x();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__BUILDER_HPP_
