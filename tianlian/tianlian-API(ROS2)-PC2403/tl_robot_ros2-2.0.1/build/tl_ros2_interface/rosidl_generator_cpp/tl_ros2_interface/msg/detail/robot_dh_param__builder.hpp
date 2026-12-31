// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_RobotDHParam_tl
{
public:
  explicit Init_RobotDHParam_tl(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::msg::RobotDHParam tl(::tl_ros2_interface::msg::RobotDHParam::_tl_type arg)
  {
    msg_.tl = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_sp
{
public:
  explicit Init_RobotDHParam_sp(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_tl sp(::tl_ros2_interface::msg::RobotDHParam::_sp_type arg)
  {
    msg_.sp = std::move(arg);
    return Init_RobotDHParam_tl(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_pc
{
public:
  explicit Init_RobotDHParam_pc(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_sp pc(::tl_ros2_interface::msg::RobotDHParam::_pc_type arg)
  {
    msg_.pc = std::move(arg);
    return Init_RobotDHParam_sp(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_upside_down
{
public:
  explicit Init_RobotDHParam_upside_down(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_pc upside_down(::tl_ros2_interface::msg::RobotDHParam::_upside_down_type arg)
  {
    msg_.upside_down = std::move(arg);
    return Init_RobotDHParam_pc(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_convertion_ratio_j3
{
public:
  explicit Init_RobotDHParam_convertion_ratio_j3(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_upside_down convertion_ratio_j3(::tl_ros2_interface::msg::RobotDHParam::_convertion_ratio_j3_type arg)
  {
    msg_.convertion_ratio_j3 = std::move(arg);
    return Init_RobotDHParam_upside_down(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_convertion_ratio_j2
{
public:
  explicit Init_RobotDHParam_convertion_ratio_j2(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_convertion_ratio_j3 convertion_ratio_j2(::tl_ros2_interface::msg::RobotDHParam::_convertion_ratio_j2_type arg)
  {
    msg_.convertion_ratio_j2 = std::move(arg);
    return Init_RobotDHParam_convertion_ratio_j3(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_convertion_ratio_j1
{
public:
  explicit Init_RobotDHParam_convertion_ratio_j1(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_convertion_ratio_j2 convertion_ratio_j1(::tl_ros2_interface::msg::RobotDHParam::_convertion_ratio_j1_type arg)
  {
    msg_.convertion_ratio_j1 = std::move(arg);
    return Init_RobotDHParam_convertion_ratio_j2(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_convertion_ratio_z
{
public:
  explicit Init_RobotDHParam_convertion_ratio_z(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_convertion_ratio_j1 convertion_ratio_z(::tl_ros2_interface::msg::RobotDHParam::_convertion_ratio_z_type arg)
  {
    msg_.convertion_ratio_z = std::move(arg);
    return Init_RobotDHParam_convertion_ratio_j1(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_convertion_ratio_y
{
public:
  explicit Init_RobotDHParam_convertion_ratio_y(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_convertion_ratio_z convertion_ratio_y(::tl_ros2_interface::msg::RobotDHParam::_convertion_ratio_y_type arg)
  {
    msg_.convertion_ratio_y = std::move(arg);
    return Init_RobotDHParam_convertion_ratio_z(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_convertion_ratio_x
{
public:
  explicit Init_RobotDHParam_convertion_ratio_x(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_convertion_ratio_y convertion_ratio_x(::tl_ros2_interface::msg::RobotDHParam::_convertion_ratio_x_type arg)
  {
    msg_.convertion_ratio_x = std::move(arg);
    return Init_RobotDHParam_convertion_ratio_y(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_amplification_ratio
{
public:
  explicit Init_RobotDHParam_amplification_ratio(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_convertion_ratio_x amplification_ratio(::tl_ros2_interface::msg::RobotDHParam::_amplification_ratio_type arg)
  {
    msg_.amplification_ratio = std::move(arg);
    return Init_RobotDHParam_convertion_ratio_x(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_three_axis_convertion_ratio
{
public:
  explicit Init_RobotDHParam_three_axis_convertion_ratio(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_amplification_ratio three_axis_convertion_ratio(::tl_ros2_interface::msg::RobotDHParam::_three_axis_convertion_ratio_type arg)
  {
    msg_.three_axis_convertion_ratio = std::move(arg);
    return Init_RobotDHParam_amplification_ratio(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_two_axis_convertion_ratio
{
public:
  explicit Init_RobotDHParam_two_axis_convertion_ratio(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_three_axis_convertion_ratio two_axis_convertion_ratio(::tl_ros2_interface::msg::RobotDHParam::_two_axis_convertion_ratio_type arg)
  {
    msg_.two_axis_convertion_ratio = std::move(arg);
    return Init_RobotDHParam_three_axis_convertion_ratio(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_five_axis_direction
{
public:
  explicit Init_RobotDHParam_five_axis_direction(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_two_axis_convertion_ratio five_axis_direction(::tl_ros2_interface::msg::RobotDHParam::_five_axis_direction_type arg)
  {
    msg_.five_axis_direction = std::move(arg);
    return Init_RobotDHParam_two_axis_convertion_ratio(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_three_axis_direction
{
public:
  explicit Init_RobotDHParam_three_axis_direction(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_five_axis_direction three_axis_direction(::tl_ros2_interface::msg::RobotDHParam::_three_axis_direction_type arg)
  {
    msg_.three_axis_direction = std::move(arg);
    return Init_RobotDHParam_five_axis_direction(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_spray_distance
{
public:
  explicit Init_RobotDHParam_spray_distance(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_three_axis_direction spray_distance(::tl_ros2_interface::msg::RobotDHParam::_spray_distance_type arg)
  {
    msg_.spray_distance = std::move(arg);
    return Init_RobotDHParam_three_axis_direction(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_uplift_lead_value
{
public:
  explicit Init_RobotDHParam_uplift_lead_value(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_spray_distance uplift_lead_value(::tl_ros2_interface::msg::RobotDHParam::_uplift_lead_value_type arg)
  {
    msg_.uplift_lead_value = std::move(arg);
    return Init_RobotDHParam_spray_distance(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_sliding_lead_value
{
public:
  explicit Init_RobotDHParam_sliding_lead_value(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_uplift_lead_value sliding_lead_value(::tl_ros2_interface::msg::RobotDHParam::_sliding_lead_value_type arg)
  {
    msg_.sliding_lead_value = std::move(arg);
    return Init_RobotDHParam_uplift_lead_value(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_pitch
{
public:
  explicit Init_RobotDHParam_pitch(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_sliding_lead_value pitch(::tl_ros2_interface::msg::RobotDHParam::_pitch_type arg)
  {
    msg_.pitch = std::move(arg);
    return Init_RobotDHParam_sliding_lead_value(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_dynamic_limit_min
{
public:
  explicit Init_RobotDHParam_dynamic_limit_min(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_pitch dynamic_limit_min(::tl_ros2_interface::msg::RobotDHParam::_dynamic_limit_min_type arg)
  {
    msg_.dynamic_limit_min = std::move(arg);
    return Init_RobotDHParam_pitch(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_dynamic_limit_max
{
public:
  explicit Init_RobotDHParam_dynamic_limit_max(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_dynamic_limit_min dynamic_limit_max(::tl_ros2_interface::msg::RobotDHParam::_dynamic_limit_max_type arg)
  {
    msg_.dynamic_limit_max = std::move(arg);
    return Init_RobotDHParam_dynamic_limit_min(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_5_6
{
public:
  explicit Init_RobotDHParam_couple_coe_5_6(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_dynamic_limit_max couple_coe_5_6(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_5_6_type arg)
  {
    msg_.couple_coe_5_6 = std::move(arg);
    return Init_RobotDHParam_dynamic_limit_max(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_4_6
{
public:
  explicit Init_RobotDHParam_couple_coe_4_6(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_5_6 couple_coe_4_6(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_4_6_type arg)
  {
    msg_.couple_coe_4_6 = std::move(arg);
    return Init_RobotDHParam_couple_coe_5_6(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_4_5
{
public:
  explicit Init_RobotDHParam_couple_coe_4_5(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_4_6 couple_coe_4_5(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_4_5_type arg)
  {
    msg_.couple_coe_4_5 = std::move(arg);
    return Init_RobotDHParam_couple_coe_4_6(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_3_4
{
public:
  explicit Init_RobotDHParam_couple_coe_3_4(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_4_5 couple_coe_3_4(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_3_4_type arg)
  {
    msg_.couple_coe_3_4 = std::move(arg);
    return Init_RobotDHParam_couple_coe_4_5(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_3_2
{
public:
  explicit Init_RobotDHParam_couple_coe_3_2(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_3_4 couple_coe_3_2(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_3_2_type arg)
  {
    msg_.couple_coe_3_2 = std::move(arg);
    return Init_RobotDHParam_couple_coe_3_4(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_2_3
{
public:
  explicit Init_RobotDHParam_couple_coe_2_3(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_3_2 couple_coe_2_3(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_2_3_type arg)
  {
    msg_.couple_coe_2_3 = std::move(arg);
    return Init_RobotDHParam_couple_coe_3_2(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_couple_coe_1_2
{
public:
  explicit Init_RobotDHParam_couple_coe_1_2(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_2_3 couple_coe_1_2(::tl_ros2_interface::msg::RobotDHParam::_couple_coe_1_2_type arg)
  {
    msg_.couple_coe_1_2 = std::move(arg);
    return Init_RobotDHParam_couple_coe_2_3(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l20
{
public:
  explicit Init_RobotDHParam_l20(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_couple_coe_1_2 l20(::tl_ros2_interface::msg::RobotDHParam::_l20_type arg)
  {
    msg_.l20 = std::move(arg);
    return Init_RobotDHParam_couple_coe_1_2(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l19
{
public:
  explicit Init_RobotDHParam_l19(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l20 l19(::tl_ros2_interface::msg::RobotDHParam::_l19_type arg)
  {
    msg_.l19 = std::move(arg);
    return Init_RobotDHParam_l20(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l18
{
public:
  explicit Init_RobotDHParam_l18(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l19 l18(::tl_ros2_interface::msg::RobotDHParam::_l18_type arg)
  {
    msg_.l18 = std::move(arg);
    return Init_RobotDHParam_l19(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l17
{
public:
  explicit Init_RobotDHParam_l17(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l18 l17(::tl_ros2_interface::msg::RobotDHParam::_l17_type arg)
  {
    msg_.l17 = std::move(arg);
    return Init_RobotDHParam_l18(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l16
{
public:
  explicit Init_RobotDHParam_l16(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l17 l16(::tl_ros2_interface::msg::RobotDHParam::_l16_type arg)
  {
    msg_.l16 = std::move(arg);
    return Init_RobotDHParam_l17(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l15
{
public:
  explicit Init_RobotDHParam_l15(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l16 l15(::tl_ros2_interface::msg::RobotDHParam::_l15_type arg)
  {
    msg_.l15 = std::move(arg);
    return Init_RobotDHParam_l16(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l14
{
public:
  explicit Init_RobotDHParam_l14(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l15 l14(::tl_ros2_interface::msg::RobotDHParam::_l14_type arg)
  {
    msg_.l14 = std::move(arg);
    return Init_RobotDHParam_l15(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l13
{
public:
  explicit Init_RobotDHParam_l13(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l14 l13(::tl_ros2_interface::msg::RobotDHParam::_l13_type arg)
  {
    msg_.l13 = std::move(arg);
    return Init_RobotDHParam_l14(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l12
{
public:
  explicit Init_RobotDHParam_l12(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l13 l12(::tl_ros2_interface::msg::RobotDHParam::_l12_type arg)
  {
    msg_.l12 = std::move(arg);
    return Init_RobotDHParam_l13(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l11
{
public:
  explicit Init_RobotDHParam_l11(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l12 l11(::tl_ros2_interface::msg::RobotDHParam::_l11_type arg)
  {
    msg_.l11 = std::move(arg);
    return Init_RobotDHParam_l12(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l10
{
public:
  explicit Init_RobotDHParam_l10(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l11 l10(::tl_ros2_interface::msg::RobotDHParam::_l10_type arg)
  {
    msg_.l10 = std::move(arg);
    return Init_RobotDHParam_l11(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l9
{
public:
  explicit Init_RobotDHParam_l9(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l10 l9(::tl_ros2_interface::msg::RobotDHParam::_l9_type arg)
  {
    msg_.l9 = std::move(arg);
    return Init_RobotDHParam_l10(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l8
{
public:
  explicit Init_RobotDHParam_l8(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l9 l8(::tl_ros2_interface::msg::RobotDHParam::_l8_type arg)
  {
    msg_.l8 = std::move(arg);
    return Init_RobotDHParam_l9(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l7
{
public:
  explicit Init_RobotDHParam_l7(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l8 l7(::tl_ros2_interface::msg::RobotDHParam::_l7_type arg)
  {
    msg_.l7 = std::move(arg);
    return Init_RobotDHParam_l8(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l6
{
public:
  explicit Init_RobotDHParam_l6(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l7 l6(::tl_ros2_interface::msg::RobotDHParam::_l6_type arg)
  {
    msg_.l6 = std::move(arg);
    return Init_RobotDHParam_l7(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l5
{
public:
  explicit Init_RobotDHParam_l5(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l6 l5(::tl_ros2_interface::msg::RobotDHParam::_l5_type arg)
  {
    msg_.l5 = std::move(arg);
    return Init_RobotDHParam_l6(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l4
{
public:
  explicit Init_RobotDHParam_l4(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l5 l4(::tl_ros2_interface::msg::RobotDHParam::_l4_type arg)
  {
    msg_.l4 = std::move(arg);
    return Init_RobotDHParam_l5(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l3
{
public:
  explicit Init_RobotDHParam_l3(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l4 l3(::tl_ros2_interface::msg::RobotDHParam::_l3_type arg)
  {
    msg_.l3 = std::move(arg);
    return Init_RobotDHParam_l4(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l2
{
public:
  explicit Init_RobotDHParam_l2(::tl_ros2_interface::msg::RobotDHParam & msg)
  : msg_(msg)
  {}
  Init_RobotDHParam_l3 l2(::tl_ros2_interface::msg::RobotDHParam::_l2_type arg)
  {
    msg_.l2 = std::move(arg);
    return Init_RobotDHParam_l3(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

class Init_RobotDHParam_l1
{
public:
  Init_RobotDHParam_l1()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_RobotDHParam_l2 l1(::tl_ros2_interface::msg::RobotDHParam::_l1_type arg)
  {
    msg_.l1 = std::move(arg);
    return Init_RobotDHParam_l2(msg_);
  }

private:
  ::tl_ros2_interface::msg::RobotDHParam msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::RobotDHParam>()
{
  return tl_ros2_interface::msg::builder::Init_RobotDHParam_l1();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__BUILDER_HPP_
