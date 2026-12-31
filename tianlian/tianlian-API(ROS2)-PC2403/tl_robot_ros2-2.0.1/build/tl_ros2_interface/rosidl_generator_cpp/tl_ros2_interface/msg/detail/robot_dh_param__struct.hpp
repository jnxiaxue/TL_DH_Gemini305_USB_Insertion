// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__RobotDHParam __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__RobotDHParam __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct RobotDHParam_
{
  using Type = RobotDHParam_<ContainerAllocator>;

  explicit RobotDHParam_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->l1 = 0.0;
      this->l2 = 0.0;
      this->l3 = 0.0;
      this->l4 = 0.0;
      this->l5 = 0.0;
      this->l6 = 0.0;
      this->l7 = 0.0;
      this->l8 = 0.0;
      this->l9 = 0.0;
      this->l10 = 0.0;
      this->l11 = 0.0;
      this->l12 = 0.0;
      this->l13 = 0.0;
      this->l14 = 0.0;
      this->l15 = 0.0;
      this->l16 = 0.0;
      this->l17 = 0.0;
      this->l18 = 0.0;
      this->l19 = 0.0;
      this->l20 = 0.0;
      this->couple_coe_1_2 = 0.0;
      this->couple_coe_2_3 = 0.0;
      this->couple_coe_3_2 = 0.0;
      this->couple_coe_3_4 = 0.0;
      this->couple_coe_4_5 = 0.0;
      this->couple_coe_4_6 = 0.0;
      this->couple_coe_5_6 = 0.0;
      this->dynamic_limit_max = 0.0;
      this->dynamic_limit_min = 0.0;
      this->pitch = 0.0;
      this->sliding_lead_value = 0.0;
      this->uplift_lead_value = 0.0;
      this->spray_distance = 0.0;
      this->three_axis_direction = 0.0;
      this->five_axis_direction = 0.0;
      this->two_axis_convertion_ratio = 0.0;
      this->three_axis_convertion_ratio = 0.0;
      this->amplification_ratio = 0.0;
      this->convertion_ratio_x = 0.0;
      this->convertion_ratio_y = 0.0;
      this->convertion_ratio_z = 0.0;
      this->convertion_ratio_j1 = 0.0;
      this->convertion_ratio_j2 = 0.0;
      this->convertion_ratio_j3 = 0.0;
      this->upside_down = 0l;
      this->pc = 0.0;
    }
  }

  explicit RobotDHParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->l1 = 0.0;
      this->l2 = 0.0;
      this->l3 = 0.0;
      this->l4 = 0.0;
      this->l5 = 0.0;
      this->l6 = 0.0;
      this->l7 = 0.0;
      this->l8 = 0.0;
      this->l9 = 0.0;
      this->l10 = 0.0;
      this->l11 = 0.0;
      this->l12 = 0.0;
      this->l13 = 0.0;
      this->l14 = 0.0;
      this->l15 = 0.0;
      this->l16 = 0.0;
      this->l17 = 0.0;
      this->l18 = 0.0;
      this->l19 = 0.0;
      this->l20 = 0.0;
      this->couple_coe_1_2 = 0.0;
      this->couple_coe_2_3 = 0.0;
      this->couple_coe_3_2 = 0.0;
      this->couple_coe_3_4 = 0.0;
      this->couple_coe_4_5 = 0.0;
      this->couple_coe_4_6 = 0.0;
      this->couple_coe_5_6 = 0.0;
      this->dynamic_limit_max = 0.0;
      this->dynamic_limit_min = 0.0;
      this->pitch = 0.0;
      this->sliding_lead_value = 0.0;
      this->uplift_lead_value = 0.0;
      this->spray_distance = 0.0;
      this->three_axis_direction = 0.0;
      this->five_axis_direction = 0.0;
      this->two_axis_convertion_ratio = 0.0;
      this->three_axis_convertion_ratio = 0.0;
      this->amplification_ratio = 0.0;
      this->convertion_ratio_x = 0.0;
      this->convertion_ratio_y = 0.0;
      this->convertion_ratio_z = 0.0;
      this->convertion_ratio_j1 = 0.0;
      this->convertion_ratio_j2 = 0.0;
      this->convertion_ratio_j3 = 0.0;
      this->upside_down = 0l;
      this->pc = 0.0;
    }
  }

  // field types and members
  using _l1_type =
    double;
  _l1_type l1;
  using _l2_type =
    double;
  _l2_type l2;
  using _l3_type =
    double;
  _l3_type l3;
  using _l4_type =
    double;
  _l4_type l4;
  using _l5_type =
    double;
  _l5_type l5;
  using _l6_type =
    double;
  _l6_type l6;
  using _l7_type =
    double;
  _l7_type l7;
  using _l8_type =
    double;
  _l8_type l8;
  using _l9_type =
    double;
  _l9_type l9;
  using _l10_type =
    double;
  _l10_type l10;
  using _l11_type =
    double;
  _l11_type l11;
  using _l12_type =
    double;
  _l12_type l12;
  using _l13_type =
    double;
  _l13_type l13;
  using _l14_type =
    double;
  _l14_type l14;
  using _l15_type =
    double;
  _l15_type l15;
  using _l16_type =
    double;
  _l16_type l16;
  using _l17_type =
    double;
  _l17_type l17;
  using _l18_type =
    double;
  _l18_type l18;
  using _l19_type =
    double;
  _l19_type l19;
  using _l20_type =
    double;
  _l20_type l20;
  using _couple_coe_1_2_type =
    double;
  _couple_coe_1_2_type couple_coe_1_2;
  using _couple_coe_2_3_type =
    double;
  _couple_coe_2_3_type couple_coe_2_3;
  using _couple_coe_3_2_type =
    double;
  _couple_coe_3_2_type couple_coe_3_2;
  using _couple_coe_3_4_type =
    double;
  _couple_coe_3_4_type couple_coe_3_4;
  using _couple_coe_4_5_type =
    double;
  _couple_coe_4_5_type couple_coe_4_5;
  using _couple_coe_4_6_type =
    double;
  _couple_coe_4_6_type couple_coe_4_6;
  using _couple_coe_5_6_type =
    double;
  _couple_coe_5_6_type couple_coe_5_6;
  using _dynamic_limit_max_type =
    double;
  _dynamic_limit_max_type dynamic_limit_max;
  using _dynamic_limit_min_type =
    double;
  _dynamic_limit_min_type dynamic_limit_min;
  using _pitch_type =
    double;
  _pitch_type pitch;
  using _sliding_lead_value_type =
    double;
  _sliding_lead_value_type sliding_lead_value;
  using _uplift_lead_value_type =
    double;
  _uplift_lead_value_type uplift_lead_value;
  using _spray_distance_type =
    double;
  _spray_distance_type spray_distance;
  using _three_axis_direction_type =
    double;
  _three_axis_direction_type three_axis_direction;
  using _five_axis_direction_type =
    double;
  _five_axis_direction_type five_axis_direction;
  using _two_axis_convertion_ratio_type =
    double;
  _two_axis_convertion_ratio_type two_axis_convertion_ratio;
  using _three_axis_convertion_ratio_type =
    double;
  _three_axis_convertion_ratio_type three_axis_convertion_ratio;
  using _amplification_ratio_type =
    double;
  _amplification_ratio_type amplification_ratio;
  using _convertion_ratio_x_type =
    double;
  _convertion_ratio_x_type convertion_ratio_x;
  using _convertion_ratio_y_type =
    double;
  _convertion_ratio_y_type convertion_ratio_y;
  using _convertion_ratio_z_type =
    double;
  _convertion_ratio_z_type convertion_ratio_z;
  using _convertion_ratio_j1_type =
    double;
  _convertion_ratio_j1_type convertion_ratio_j1;
  using _convertion_ratio_j2_type =
    double;
  _convertion_ratio_j2_type convertion_ratio_j2;
  using _convertion_ratio_j3_type =
    double;
  _convertion_ratio_j3_type convertion_ratio_j3;
  using _upside_down_type =
    int32_t;
  _upside_down_type upside_down;
  using _pc_type =
    double;
  _pc_type pc;
  using _sp_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _sp_type sp;
  using _tl_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _tl_type tl;

  // setters for named parameter idiom
  Type & set__l1(
    const double & _arg)
  {
    this->l1 = _arg;
    return *this;
  }
  Type & set__l2(
    const double & _arg)
  {
    this->l2 = _arg;
    return *this;
  }
  Type & set__l3(
    const double & _arg)
  {
    this->l3 = _arg;
    return *this;
  }
  Type & set__l4(
    const double & _arg)
  {
    this->l4 = _arg;
    return *this;
  }
  Type & set__l5(
    const double & _arg)
  {
    this->l5 = _arg;
    return *this;
  }
  Type & set__l6(
    const double & _arg)
  {
    this->l6 = _arg;
    return *this;
  }
  Type & set__l7(
    const double & _arg)
  {
    this->l7 = _arg;
    return *this;
  }
  Type & set__l8(
    const double & _arg)
  {
    this->l8 = _arg;
    return *this;
  }
  Type & set__l9(
    const double & _arg)
  {
    this->l9 = _arg;
    return *this;
  }
  Type & set__l10(
    const double & _arg)
  {
    this->l10 = _arg;
    return *this;
  }
  Type & set__l11(
    const double & _arg)
  {
    this->l11 = _arg;
    return *this;
  }
  Type & set__l12(
    const double & _arg)
  {
    this->l12 = _arg;
    return *this;
  }
  Type & set__l13(
    const double & _arg)
  {
    this->l13 = _arg;
    return *this;
  }
  Type & set__l14(
    const double & _arg)
  {
    this->l14 = _arg;
    return *this;
  }
  Type & set__l15(
    const double & _arg)
  {
    this->l15 = _arg;
    return *this;
  }
  Type & set__l16(
    const double & _arg)
  {
    this->l16 = _arg;
    return *this;
  }
  Type & set__l17(
    const double & _arg)
  {
    this->l17 = _arg;
    return *this;
  }
  Type & set__l18(
    const double & _arg)
  {
    this->l18 = _arg;
    return *this;
  }
  Type & set__l19(
    const double & _arg)
  {
    this->l19 = _arg;
    return *this;
  }
  Type & set__l20(
    const double & _arg)
  {
    this->l20 = _arg;
    return *this;
  }
  Type & set__couple_coe_1_2(
    const double & _arg)
  {
    this->couple_coe_1_2 = _arg;
    return *this;
  }
  Type & set__couple_coe_2_3(
    const double & _arg)
  {
    this->couple_coe_2_3 = _arg;
    return *this;
  }
  Type & set__couple_coe_3_2(
    const double & _arg)
  {
    this->couple_coe_3_2 = _arg;
    return *this;
  }
  Type & set__couple_coe_3_4(
    const double & _arg)
  {
    this->couple_coe_3_4 = _arg;
    return *this;
  }
  Type & set__couple_coe_4_5(
    const double & _arg)
  {
    this->couple_coe_4_5 = _arg;
    return *this;
  }
  Type & set__couple_coe_4_6(
    const double & _arg)
  {
    this->couple_coe_4_6 = _arg;
    return *this;
  }
  Type & set__couple_coe_5_6(
    const double & _arg)
  {
    this->couple_coe_5_6 = _arg;
    return *this;
  }
  Type & set__dynamic_limit_max(
    const double & _arg)
  {
    this->dynamic_limit_max = _arg;
    return *this;
  }
  Type & set__dynamic_limit_min(
    const double & _arg)
  {
    this->dynamic_limit_min = _arg;
    return *this;
  }
  Type & set__pitch(
    const double & _arg)
  {
    this->pitch = _arg;
    return *this;
  }
  Type & set__sliding_lead_value(
    const double & _arg)
  {
    this->sliding_lead_value = _arg;
    return *this;
  }
  Type & set__uplift_lead_value(
    const double & _arg)
  {
    this->uplift_lead_value = _arg;
    return *this;
  }
  Type & set__spray_distance(
    const double & _arg)
  {
    this->spray_distance = _arg;
    return *this;
  }
  Type & set__three_axis_direction(
    const double & _arg)
  {
    this->three_axis_direction = _arg;
    return *this;
  }
  Type & set__five_axis_direction(
    const double & _arg)
  {
    this->five_axis_direction = _arg;
    return *this;
  }
  Type & set__two_axis_convertion_ratio(
    const double & _arg)
  {
    this->two_axis_convertion_ratio = _arg;
    return *this;
  }
  Type & set__three_axis_convertion_ratio(
    const double & _arg)
  {
    this->three_axis_convertion_ratio = _arg;
    return *this;
  }
  Type & set__amplification_ratio(
    const double & _arg)
  {
    this->amplification_ratio = _arg;
    return *this;
  }
  Type & set__convertion_ratio_x(
    const double & _arg)
  {
    this->convertion_ratio_x = _arg;
    return *this;
  }
  Type & set__convertion_ratio_y(
    const double & _arg)
  {
    this->convertion_ratio_y = _arg;
    return *this;
  }
  Type & set__convertion_ratio_z(
    const double & _arg)
  {
    this->convertion_ratio_z = _arg;
    return *this;
  }
  Type & set__convertion_ratio_j1(
    const double & _arg)
  {
    this->convertion_ratio_j1 = _arg;
    return *this;
  }
  Type & set__convertion_ratio_j2(
    const double & _arg)
  {
    this->convertion_ratio_j2 = _arg;
    return *this;
  }
  Type & set__convertion_ratio_j3(
    const double & _arg)
  {
    this->convertion_ratio_j3 = _arg;
    return *this;
  }
  Type & set__upside_down(
    const int32_t & _arg)
  {
    this->upside_down = _arg;
    return *this;
  }
  Type & set__pc(
    const double & _arg)
  {
    this->pc = _arg;
    return *this;
  }
  Type & set__sp(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->sp = _arg;
    return *this;
  }
  Type & set__tl(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->tl = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__RobotDHParam
    std::shared_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__RobotDHParam
    std::shared_ptr<tl_ros2_interface::msg::RobotDHParam_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const RobotDHParam_ & other) const
  {
    if (this->l1 != other.l1) {
      return false;
    }
    if (this->l2 != other.l2) {
      return false;
    }
    if (this->l3 != other.l3) {
      return false;
    }
    if (this->l4 != other.l4) {
      return false;
    }
    if (this->l5 != other.l5) {
      return false;
    }
    if (this->l6 != other.l6) {
      return false;
    }
    if (this->l7 != other.l7) {
      return false;
    }
    if (this->l8 != other.l8) {
      return false;
    }
    if (this->l9 != other.l9) {
      return false;
    }
    if (this->l10 != other.l10) {
      return false;
    }
    if (this->l11 != other.l11) {
      return false;
    }
    if (this->l12 != other.l12) {
      return false;
    }
    if (this->l13 != other.l13) {
      return false;
    }
    if (this->l14 != other.l14) {
      return false;
    }
    if (this->l15 != other.l15) {
      return false;
    }
    if (this->l16 != other.l16) {
      return false;
    }
    if (this->l17 != other.l17) {
      return false;
    }
    if (this->l18 != other.l18) {
      return false;
    }
    if (this->l19 != other.l19) {
      return false;
    }
    if (this->l20 != other.l20) {
      return false;
    }
    if (this->couple_coe_1_2 != other.couple_coe_1_2) {
      return false;
    }
    if (this->couple_coe_2_3 != other.couple_coe_2_3) {
      return false;
    }
    if (this->couple_coe_3_2 != other.couple_coe_3_2) {
      return false;
    }
    if (this->couple_coe_3_4 != other.couple_coe_3_4) {
      return false;
    }
    if (this->couple_coe_4_5 != other.couple_coe_4_5) {
      return false;
    }
    if (this->couple_coe_4_6 != other.couple_coe_4_6) {
      return false;
    }
    if (this->couple_coe_5_6 != other.couple_coe_5_6) {
      return false;
    }
    if (this->dynamic_limit_max != other.dynamic_limit_max) {
      return false;
    }
    if (this->dynamic_limit_min != other.dynamic_limit_min) {
      return false;
    }
    if (this->pitch != other.pitch) {
      return false;
    }
    if (this->sliding_lead_value != other.sliding_lead_value) {
      return false;
    }
    if (this->uplift_lead_value != other.uplift_lead_value) {
      return false;
    }
    if (this->spray_distance != other.spray_distance) {
      return false;
    }
    if (this->three_axis_direction != other.three_axis_direction) {
      return false;
    }
    if (this->five_axis_direction != other.five_axis_direction) {
      return false;
    }
    if (this->two_axis_convertion_ratio != other.two_axis_convertion_ratio) {
      return false;
    }
    if (this->three_axis_convertion_ratio != other.three_axis_convertion_ratio) {
      return false;
    }
    if (this->amplification_ratio != other.amplification_ratio) {
      return false;
    }
    if (this->convertion_ratio_x != other.convertion_ratio_x) {
      return false;
    }
    if (this->convertion_ratio_y != other.convertion_ratio_y) {
      return false;
    }
    if (this->convertion_ratio_z != other.convertion_ratio_z) {
      return false;
    }
    if (this->convertion_ratio_j1 != other.convertion_ratio_j1) {
      return false;
    }
    if (this->convertion_ratio_j2 != other.convertion_ratio_j2) {
      return false;
    }
    if (this->convertion_ratio_j3 != other.convertion_ratio_j3) {
      return false;
    }
    if (this->upside_down != other.upside_down) {
      return false;
    }
    if (this->pc != other.pc) {
      return false;
    }
    if (this->sp != other.sp) {
      return false;
    }
    if (this->tl != other.tl) {
      return false;
    }
    return true;
  }
  bool operator!=(const RobotDHParam_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct RobotDHParam_

// alias to use template instance with default allocator
using RobotDHParam =
  tl_ros2_interface::msg::RobotDHParam_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__STRUCT_HPP_
