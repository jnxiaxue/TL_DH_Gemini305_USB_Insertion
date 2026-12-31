// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/robot_joint_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_RobotJointParam_direction
{
public:
  explicit Init_RobotJointParam_direction(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::RobotJointParam direction(::tl_ros2_interface::msg::RobotJointParam::_direction_type arg)
  {
    msg_.direction = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_max_dec
{
public:
  explicit Init_RobotJointParam_max_dec(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_direction max_dec(::tl_ros2_interface::msg::RobotJointParam::_max_dec_type arg)
  {
    msg_.max_dec = std::move(arg);
    return Init_RobotJointParam_direction(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_max_acc
{
public:
  explicit Init_RobotJointParam_max_acc(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_max_dec max_acc(::tl_ros2_interface::msg::RobotJointParam::_max_acc_type arg)
  {
    msg_.max_acc = std::move(arg);
    return Init_RobotJointParam_max_dec(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_rated_devel
{
public:
  explicit Init_RobotJointParam_rated_devel(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_max_acc rated_devel(::tl_ros2_interface::msg::RobotJointParam::_rated_devel_type arg)
  {
    msg_.rated_devel = std::move(arg);
    return Init_RobotJointParam_max_acc(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_rated_vel
{
public:
  explicit Init_RobotJointParam_rated_vel(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_rated_devel rated_vel(::tl_ros2_interface::msg::RobotJointParam::_rated_vel_type arg)
  {
    msg_.rated_vel = std::move(arg);
    return Init_RobotJointParam_rated_devel(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_max_derot_speed
{
public:
  explicit Init_RobotJointParam_max_derot_speed(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_rated_vel max_derot_speed(::tl_ros2_interface::msg::RobotJointParam::_max_derot_speed_type arg)
  {
    msg_.max_derot_speed = std::move(arg);
    return Init_RobotJointParam_rated_vel(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_max_rot_speed
{
public:
  explicit Init_RobotJointParam_max_rot_speed(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_max_derot_speed max_rot_speed(::tl_ros2_interface::msg::RobotJointParam::_max_rot_speed_type arg)
  {
    msg_.max_rot_speed = std::move(arg);
    return Init_RobotJointParam_max_derot_speed(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_rated_derot_speed
{
public:
  explicit Init_RobotJointParam_rated_derot_speed(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_max_rot_speed rated_derot_speed(::tl_ros2_interface::msg::RobotJointParam::_rated_derot_speed_type arg)
  {
    msg_.rated_derot_speed = std::move(arg);
    return Init_RobotJointParam_max_rot_speed(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_rated_rot_speed
{
public:
  explicit Init_RobotJointParam_rated_rot_speed(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_rated_derot_speed rated_rot_speed(::tl_ros2_interface::msg::RobotJointParam::_rated_rot_speed_type arg)
  {
    msg_.rated_rot_speed = std::move(arg);
    return Init_RobotJointParam_rated_derot_speed(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_neg_sw_limit
{
public:
  explicit Init_RobotJointParam_neg_sw_limit(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_rated_rot_speed neg_sw_limit(::tl_ros2_interface::msg::RobotJointParam::_neg_sw_limit_type arg)
  {
    msg_.neg_sw_limit = std::move(arg);
    return Init_RobotJointParam_rated_rot_speed(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_pos_sw_limit
{
public:
  explicit Init_RobotJointParam_pos_sw_limit(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_neg_sw_limit pos_sw_limit(::tl_ros2_interface::msg::RobotJointParam::_pos_sw_limit_type arg)
  {
    msg_.pos_sw_limit = std::move(arg);
    return Init_RobotJointParam_neg_sw_limit(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_encoder_resolution
{
public:
  explicit Init_RobotJointParam_encoder_resolution(::tl_ros2_interface::msg::RobotJointParam & msg)
  : msg_(msg)
  {}
  Init_RobotJointParam_pos_sw_limit encoder_resolution(::tl_ros2_interface::msg::RobotJointParam::_encoder_resolution_type arg)
  {
    msg_.encoder_resolution = std::move(arg);
    return Init_RobotJointParam_pos_sw_limit(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

class Init_RobotJointParam_reduction_ratio
{
public:
  Init_RobotJointParam_reduction_ratio()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RobotJointParam_encoder_resolution reduction_ratio(::tl_ros2_interface::msg::RobotJointParam::_reduction_ratio_type arg)
  {
    msg_.reduction_ratio = std::move(arg);
    return Init_RobotJointParam_encoder_resolution(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotJointParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::RobotJointParam>()
{
  return tl_ros2_interface::msg::builder::Init_RobotJointParam_reduction_ratio();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__BUILDER_HPP_
