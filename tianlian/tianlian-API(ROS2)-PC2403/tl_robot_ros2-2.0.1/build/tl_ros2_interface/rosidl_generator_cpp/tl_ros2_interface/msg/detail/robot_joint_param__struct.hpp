// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__RobotJointParam __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__RobotJointParam __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct RobotJointParam_
{
  using Type = RobotJointParam_<ContainerAllocator>;

  explicit RobotJointParam_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->reduction_ratio = 0.0;
      this->encoder_resolution = 0l;
      this->pos_sw_limit = 0.0;
      this->neg_sw_limit = 0.0;
      this->rated_rot_speed = 0.0;
      this->rated_derot_speed = 0.0;
      this->max_rot_speed = 0.0;
      this->max_derot_speed = 0.0;
      this->rated_vel = 0.0;
      this->rated_devel = 0.0;
      this->max_acc = 0.0;
      this->max_dec = 0.0;
      this->direction = 0l;
    }
  }

  explicit RobotJointParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->reduction_ratio = 0.0;
      this->encoder_resolution = 0l;
      this->pos_sw_limit = 0.0;
      this->neg_sw_limit = 0.0;
      this->rated_rot_speed = 0.0;
      this->rated_derot_speed = 0.0;
      this->max_rot_speed = 0.0;
      this->max_derot_speed = 0.0;
      this->rated_vel = 0.0;
      this->rated_devel = 0.0;
      this->max_acc = 0.0;
      this->max_dec = 0.0;
      this->direction = 0l;
    }
  }

  // field types and members
  using _reduction_ratio_type =
    double;
  _reduction_ratio_type reduction_ratio;
  using _encoder_resolution_type =
    int32_t;
  _encoder_resolution_type encoder_resolution;
  using _pos_sw_limit_type =
    double;
  _pos_sw_limit_type pos_sw_limit;
  using _neg_sw_limit_type =
    double;
  _neg_sw_limit_type neg_sw_limit;
  using _rated_rot_speed_type =
    double;
  _rated_rot_speed_type rated_rot_speed;
  using _rated_derot_speed_type =
    double;
  _rated_derot_speed_type rated_derot_speed;
  using _max_rot_speed_type =
    double;
  _max_rot_speed_type max_rot_speed;
  using _max_derot_speed_type =
    double;
  _max_derot_speed_type max_derot_speed;
  using _rated_vel_type =
    double;
  _rated_vel_type rated_vel;
  using _rated_devel_type =
    double;
  _rated_devel_type rated_devel;
  using _max_acc_type =
    double;
  _max_acc_type max_acc;
  using _max_dec_type =
    double;
  _max_dec_type max_dec;
  using _direction_type =
    int32_t;
  _direction_type direction;

  // setters for named parameter idiom
  Type & set__reduction_ratio(
    const double & _arg)
  {
    this->reduction_ratio = _arg;
    return *this;
  }
  Type & set__encoder_resolution(
    const int32_t & _arg)
  {
    this->encoder_resolution = _arg;
    return *this;
  }
  Type & set__pos_sw_limit(
    const double & _arg)
  {
    this->pos_sw_limit = _arg;
    return *this;
  }
  Type & set__neg_sw_limit(
    const double & _arg)
  {
    this->neg_sw_limit = _arg;
    return *this;
  }
  Type & set__rated_rot_speed(
    const double & _arg)
  {
    this->rated_rot_speed = _arg;
    return *this;
  }
  Type & set__rated_derot_speed(
    const double & _arg)
  {
    this->rated_derot_speed = _arg;
    return *this;
  }
  Type & set__max_rot_speed(
    const double & _arg)
  {
    this->max_rot_speed = _arg;
    return *this;
  }
  Type & set__max_derot_speed(
    const double & _arg)
  {
    this->max_derot_speed = _arg;
    return *this;
  }
  Type & set__rated_vel(
    const double & _arg)
  {
    this->rated_vel = _arg;
    return *this;
  }
  Type & set__rated_devel(
    const double & _arg)
  {
    this->rated_devel = _arg;
    return *this;
  }
  Type & set__max_acc(
    const double & _arg)
  {
    this->max_acc = _arg;
    return *this;
  }
  Type & set__max_dec(
    const double & _arg)
  {
    this->max_dec = _arg;
    return *this;
  }
  Type & set__direction(
    const int32_t & _arg)
  {
    this->direction = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__RobotJointParam
    std::shared_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__RobotJointParam
    std::shared_ptr<tl_ros2_interface::msg::RobotJointParam_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const RobotJointParam_ & other) const
  {
    if (this->reduction_ratio != other.reduction_ratio) {
      return false;
    }
    if (this->encoder_resolution != other.encoder_resolution) {
      return false;
    }
    if (this->pos_sw_limit != other.pos_sw_limit) {
      return false;
    }
    if (this->neg_sw_limit != other.neg_sw_limit) {
      return false;
    }
    if (this->rated_rot_speed != other.rated_rot_speed) {
      return false;
    }
    if (this->rated_derot_speed != other.rated_derot_speed) {
      return false;
    }
    if (this->max_rot_speed != other.max_rot_speed) {
      return false;
    }
    if (this->max_derot_speed != other.max_derot_speed) {
      return false;
    }
    if (this->rated_vel != other.rated_vel) {
      return false;
    }
    if (this->rated_devel != other.rated_devel) {
      return false;
    }
    if (this->max_acc != other.max_acc) {
      return false;
    }
    if (this->max_dec != other.max_dec) {
      return false;
    }
    if (this->direction != other.direction) {
      return false;
    }
    return true;
  }
  bool operator!=(const RobotJointParam_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct RobotJointParam_

// alias to use template instance with default allocator
using RobotJointParam =
  tl_ros2_interface::msg::RobotJointParam_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__STRUCT_HPP_
