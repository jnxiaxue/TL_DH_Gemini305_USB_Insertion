// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/move_command__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_MoveCommand_para_sync
{
public:
  explicit Init_MoveCommand_para_sync(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::MoveCommand para_sync(::tl_ros2_interface::msg::MoveCommand::_para_sync_type arg)
  {
    msg_.para_sync = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_spin
{
public:
  explicit Init_MoveCommand_spin(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_para_sync spin(::tl_ros2_interface::msg::MoveCommand::_spin_type arg)
  {
    msg_.spin = std::move(arg);
    return Init_MoveCommand_para_sync(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_configuration
{
public:
  explicit Init_MoveCommand_configuration(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_spin configuration(::tl_ros2_interface::msg::MoveCommand::_configuration_type arg)
  {
    msg_.configuration = std::move(arg);
    return Init_MoveCommand_spin(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_posidtype
{
public:
  explicit Init_MoveCommand_posidtype(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_configuration posidtype(::tl_ros2_interface::msg::MoveCommand::_posidtype_type arg)
  {
    msg_.posidtype = std::move(arg);
    return Init_MoveCommand_configuration(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_user_num
{
public:
  explicit Init_MoveCommand_user_num(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_posidtype user_num(::tl_ros2_interface::msg::MoveCommand::_user_num_type arg)
  {
    msg_.user_num = std::move(arg);
    return Init_MoveCommand_posidtype(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_tool_num
{
public:
  explicit Init_MoveCommand_tool_num(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_user_num tool_num(::tl_ros2_interface::msg::MoveCommand::_tool_num_type arg)
  {
    msg_.tool_num = std::move(arg);
    return Init_MoveCommand_user_num(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_time
{
public:
  explicit Init_MoveCommand_time(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_tool_num time(::tl_ros2_interface::msg::MoveCommand::_time_type arg)
  {
    msg_.time = std::move(arg);
    return Init_MoveCommand_tool_num(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_pl
{
public:
  explicit Init_MoveCommand_pl(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_time pl(::tl_ros2_interface::msg::MoveCommand::_pl_type arg)
  {
    msg_.pl = std::move(arg);
    return Init_MoveCommand_time(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_dec
{
public:
  explicit Init_MoveCommand_dec(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_pl dec(::tl_ros2_interface::msg::MoveCommand::_dec_type arg)
  {
    msg_.dec = std::move(arg);
    return Init_MoveCommand_pl(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_acc
{
public:
  explicit Init_MoveCommand_acc(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_dec acc(::tl_ros2_interface::msg::MoveCommand::_acc_type arg)
  {
    msg_.acc = std::move(arg);
    return Init_MoveCommand_dec(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_velocity_sync
{
public:
  explicit Init_MoveCommand_velocity_sync(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_acc velocity_sync(::tl_ros2_interface::msg::MoveCommand::_velocity_sync_type arg)
  {
    msg_.velocity_sync = std::move(arg);
    return Init_MoveCommand_acc(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_velocity
{
public:
  explicit Init_MoveCommand_velocity(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_velocity_sync velocity(::tl_ros2_interface::msg::MoveCommand::_velocity_type arg)
  {
    msg_.velocity = std::move(arg);
    return Init_MoveCommand_velocity_sync(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_coord
{
public:
  explicit Init_MoveCommand_coord(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_velocity coord(::tl_ros2_interface::msg::MoveCommand::_coord_type arg)
  {
    msg_.coord = std::move(arg);
    return Init_MoveCommand_velocity(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_target_pos_type
{
public:
  explicit Init_MoveCommand_target_pos_type(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_coord target_pos_type(::tl_ros2_interface::msg::MoveCommand::_target_pos_type_type arg)
  {
    msg_.target_pos_type = std::move(arg);
    return Init_MoveCommand_coord(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_target_pos_name
{
public:
  explicit Init_MoveCommand_target_pos_name(::tl_ros2_interface::msg::MoveCommand & msg)
  : msg_(msg)
  {}
  Init_MoveCommand_target_pos_type target_pos_name(::tl_ros2_interface::msg::MoveCommand::_target_pos_name_type arg)
  {
    msg_.target_pos_name = std::move(arg);
    return Init_MoveCommand_target_pos_type(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

class Init_MoveCommand_target_pos_value
{
public:
  Init_MoveCommand_target_pos_value()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_MoveCommand_target_pos_name target_pos_value(::tl_ros2_interface::msg::MoveCommand::_target_pos_value_type arg)
  {
    msg_.target_pos_value = std::move(arg);
    return Init_MoveCommand_target_pos_name(msg_);
  }

private:
  ::tl_ros2_interface::msg::MoveCommand msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::MoveCommand>()
{
  return tl_ros2_interface::msg::builder::Init_MoveCommand_target_pos_value();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__BUILDER_HPP_
