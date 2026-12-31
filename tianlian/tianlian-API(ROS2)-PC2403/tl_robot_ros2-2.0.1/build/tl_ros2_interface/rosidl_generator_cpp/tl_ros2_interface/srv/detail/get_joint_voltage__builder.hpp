// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:srv/GetJointVoltage.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__BUILDER_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/srv/detail/get_joint_voltage__struct.hpp"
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
auto build<::tl_ros2_interface::srv::GetJointVoltage_Request>()
{
  return ::tl_ros2_interface::srv::GetJointVoltage_Request(rosidl_runtime_cpp::MessageInitialization::ZERO);
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace srv
{

namespace builder
{

class Init_GetJointVoltage_Response_positioner_voltage
{
public:
  explicit Init_GetJointVoltage_Response_positioner_voltage(::tl_ros2_interface::srv::GetJointVoltage_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::srv::GetJointVoltage_Response positioner_voltage(::tl_ros2_interface::srv::GetJointVoltage_Response::_positioner_voltage_type arg)
  {
    msg_.positioner_voltage = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetJointVoltage_Response msg_;
};

class Init_GetJointVoltage_Response_joint_voltage
{
public:
  explicit Init_GetJointVoltage_Response_joint_voltage(::tl_ros2_interface::srv::GetJointVoltage_Response & msg)
  : msg_(msg)
  {}
  Init_GetJointVoltage_Response_positioner_voltage joint_voltage(::tl_ros2_interface::srv::GetJointVoltage_Response::_joint_voltage_type arg)
  {
    msg_.joint_voltage = std::move(arg);
    return Init_GetJointVoltage_Response_positioner_voltage(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetJointVoltage_Response msg_;
};

class Init_GetJointVoltage_Response_message
{
public:
  explicit Init_GetJointVoltage_Response_message(::tl_ros2_interface::srv::GetJointVoltage_Response & msg)
  : msg_(msg)
  {}
  Init_GetJointVoltage_Response_joint_voltage message(::tl_ros2_interface::srv::GetJointVoltage_Response::_message_type arg)
  {
    msg_.message = std::move(arg);
    return Init_GetJointVoltage_Response_joint_voltage(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetJointVoltage_Response msg_;
};

class Init_GetJointVoltage_Response_success
{
public:
  Init_GetJointVoltage_Response_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_GetJointVoltage_Response_message success(::tl_ros2_interface::srv::GetJointVoltage_Response::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_GetJointVoltage_Response_message(msg_);
  }

private:
  ::tl_ros2_interface::srv::GetJointVoltage_Response msg_;
};

}  // namespace builder

}  // namespace srv

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::srv::GetJointVoltage_Response>()
{
  return tl_ros2_interface::srv::builder::Init_GetJointVoltage_Response_success();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__BUILDER_HPP_
