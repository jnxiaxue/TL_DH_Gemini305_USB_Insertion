// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/ToolParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__ToolParam __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__ToolParam __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct ToolParam_
{
  using Type = ToolParam_<ContainerAllocator>;

  explicit ToolParam_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->x = 0.0;
      this->y = 0.0;
      this->z = 0.0;
      this->a = 0.0;
      this->b = 0.0;
      this->c = 0.0;
      this->payload_mass = 0.0;
      this->payload_inertia = 0.0;
      this->payload_mass_center_x = 0.0;
      this->payload_mass_center_y = 0.0;
      this->payload_mass_center_z = 0.0;
    }
  }

  explicit ToolParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->x = 0.0;
      this->y = 0.0;
      this->z = 0.0;
      this->a = 0.0;
      this->b = 0.0;
      this->c = 0.0;
      this->payload_mass = 0.0;
      this->payload_inertia = 0.0;
      this->payload_mass_center_x = 0.0;
      this->payload_mass_center_y = 0.0;
      this->payload_mass_center_z = 0.0;
    }
  }

  // field types and members
  using _x_type =
    double;
  _x_type x;
  using _y_type =
    double;
  _y_type y;
  using _z_type =
    double;
  _z_type z;
  using _a_type =
    double;
  _a_type a;
  using _b_type =
    double;
  _b_type b;
  using _c_type =
    double;
  _c_type c;
  using _payload_mass_type =
    double;
  _payload_mass_type payload_mass;
  using _payload_inertia_type =
    double;
  _payload_inertia_type payload_inertia;
  using _payload_mass_center_x_type =
    double;
  _payload_mass_center_x_type payload_mass_center_x;
  using _payload_mass_center_y_type =
    double;
  _payload_mass_center_y_type payload_mass_center_y;
  using _payload_mass_center_z_type =
    double;
  _payload_mass_center_z_type payload_mass_center_z;

  // setters for named parameter idiom
  Type & set__x(
    const double & _arg)
  {
    this->x = _arg;
    return *this;
  }
  Type & set__y(
    const double & _arg)
  {
    this->y = _arg;
    return *this;
  }
  Type & set__z(
    const double & _arg)
  {
    this->z = _arg;
    return *this;
  }
  Type & set__a(
    const double & _arg)
  {
    this->a = _arg;
    return *this;
  }
  Type & set__b(
    const double & _arg)
  {
    this->b = _arg;
    return *this;
  }
  Type & set__c(
    const double & _arg)
  {
    this->c = _arg;
    return *this;
  }
  Type & set__payload_mass(
    const double & _arg)
  {
    this->payload_mass = _arg;
    return *this;
  }
  Type & set__payload_inertia(
    const double & _arg)
  {
    this->payload_inertia = _arg;
    return *this;
  }
  Type & set__payload_mass_center_x(
    const double & _arg)
  {
    this->payload_mass_center_x = _arg;
    return *this;
  }
  Type & set__payload_mass_center_y(
    const double & _arg)
  {
    this->payload_mass_center_y = _arg;
    return *this;
  }
  Type & set__payload_mass_center_z(
    const double & _arg)
  {
    this->payload_mass_center_z = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::ToolParam_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::ToolParam_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ToolParam_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ToolParam_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__ToolParam
    std::shared_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__ToolParam
    std::shared_ptr<tl_ros2_interface::msg::ToolParam_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ToolParam_ & other) const
  {
    if (this->x != other.x) {
      return false;
    }
    if (this->y != other.y) {
      return false;
    }
    if (this->z != other.z) {
      return false;
    }
    if (this->a != other.a) {
      return false;
    }
    if (this->b != other.b) {
      return false;
    }
    if (this->c != other.c) {
      return false;
    }
    if (this->payload_mass != other.payload_mass) {
      return false;
    }
    if (this->payload_inertia != other.payload_inertia) {
      return false;
    }
    if (this->payload_mass_center_x != other.payload_mass_center_x) {
      return false;
    }
    if (this->payload_mass_center_y != other.payload_mass_center_y) {
      return false;
    }
    if (this->payload_mass_center_z != other.payload_mass_center_z) {
      return false;
    }
    return true;
  }
  bool operator!=(const ToolParam_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ToolParam_

// alias to use template instance with default allocator
using ToolParam =
  tl_ros2_interface::msg::ToolParam_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__STRUCT_HPP_
