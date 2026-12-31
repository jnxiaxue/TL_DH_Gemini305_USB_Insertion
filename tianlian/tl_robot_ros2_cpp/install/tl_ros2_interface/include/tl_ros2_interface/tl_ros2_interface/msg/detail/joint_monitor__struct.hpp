// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


// Include directives for member types
// Member 'header'
#include "std_msgs/msg/detail/header__struct.hpp"

#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__JointMonitor __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__JointMonitor __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct JointMonitor_
{
  using Type = JointMonitor_<ContainerAllocator>;

  explicit JointMonitor_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : header(_init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      std::fill<typename std::array<double, 7>::iterator, double>(this->motor_current.begin(), this->motor_current.end(), 0.0);
      std::fill<typename std::array<double, 7>::iterator, double>(this->temperature.begin(), this->temperature.end(), 0.0);
      std::fill<typename std::array<double, 7>::iterator, double>(this->joint_voltage.begin(), this->joint_voltage.end(), 0.0);
    }
  }

  explicit JointMonitor_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : header(_alloc, _init),
    motor_current(_alloc),
    temperature(_alloc),
    joint_voltage(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      std::fill<typename std::array<double, 7>::iterator, double>(this->motor_current.begin(), this->motor_current.end(), 0.0);
      std::fill<typename std::array<double, 7>::iterator, double>(this->temperature.begin(), this->temperature.end(), 0.0);
      std::fill<typename std::array<double, 7>::iterator, double>(this->joint_voltage.begin(), this->joint_voltage.end(), 0.0);
    }
  }

  // field types and members
  using _header_type =
    std_msgs::msg::Header_<ContainerAllocator>;
  _header_type header;
  using _motor_current_type =
    std::array<double, 7>;
  _motor_current_type motor_current;
  using _temperature_type =
    std::array<double, 7>;
  _temperature_type temperature;
  using _joint_voltage_type =
    std::array<double, 7>;
  _joint_voltage_type joint_voltage;

  // setters for named parameter idiom
  Type & set__header(
    const std_msgs::msg::Header_<ContainerAllocator> & _arg)
  {
    this->header = _arg;
    return *this;
  }
  Type & set__motor_current(
    const std::array<double, 7> & _arg)
  {
    this->motor_current = _arg;
    return *this;
  }
  Type & set__temperature(
    const std::array<double, 7> & _arg)
  {
    this->temperature = _arg;
    return *this;
  }
  Type & set__joint_voltage(
    const std::array<double, 7> & _arg)
  {
    this->joint_voltage = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::JointMonitor_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::JointMonitor_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::JointMonitor_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::JointMonitor_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__JointMonitor
    std::shared_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__JointMonitor
    std::shared_ptr<tl_ros2_interface::msg::JointMonitor_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const JointMonitor_ & other) const
  {
    if (this->header != other.header) {
      return false;
    }
    if (this->motor_current != other.motor_current) {
      return false;
    }
    if (this->temperature != other.temperature) {
      return false;
    }
    if (this->joint_voltage != other.joint_voltage) {
      return false;
    }
    return true;
  }
  bool operator!=(const JointMonitor_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct JointMonitor_

// alias to use template instance with default allocator
using JointMonitor =
  tl_ros2_interface::msg::JointMonitor_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__STRUCT_HPP_
