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
      this->euler_angle = 0l;
      this->mounting_angle = 0.0;
    }
  }

  explicit RobotDHParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->euler_angle = 0l;
      this->mounting_angle = 0.0;
    }
  }

  // field types and members
  using _alpha_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _alpha_type alpha;
  using _a_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _a_type a;
  using _theta_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _theta_type theta;
  using _d_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _d_type d;
  using _euler_angle_type =
    int32_t;
  _euler_angle_type euler_angle;
  using _mounting_angle_type =
    double;
  _mounting_angle_type mounting_angle;

  // setters for named parameter idiom
  Type & set__alpha(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->alpha = _arg;
    return *this;
  }
  Type & set__a(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->a = _arg;
    return *this;
  }
  Type & set__theta(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->theta = _arg;
    return *this;
  }
  Type & set__d(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->d = _arg;
    return *this;
  }
  Type & set__euler_angle(
    const int32_t & _arg)
  {
    this->euler_angle = _arg;
    return *this;
  }
  Type & set__mounting_angle(
    const double & _arg)
  {
    this->mounting_angle = _arg;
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
    if (this->alpha != other.alpha) {
      return false;
    }
    if (this->a != other.a) {
      return false;
    }
    if (this->theta != other.theta) {
      return false;
    }
    if (this->d != other.d) {
      return false;
    }
    if (this->euler_angle != other.euler_angle) {
      return false;
    }
    if (this->mounting_angle != other.mounting_angle) {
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
