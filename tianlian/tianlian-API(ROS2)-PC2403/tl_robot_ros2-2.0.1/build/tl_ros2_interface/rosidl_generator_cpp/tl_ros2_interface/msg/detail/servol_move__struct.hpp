// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/ServolMove.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__ServolMove __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__ServolMove __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct ServolMove_
{
  using Type = ServolMove_<ContainerAllocator>;

  explicit ServolMove_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->step_size = 0.0;
      this->coord = 0l;
    }
  }

  explicit ServolMove_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->step_size = 0.0;
      this->coord = 0l;
    }
  }

  // field types and members
  using _target_pose_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _target_pose_type target_pose;
  using _step_size_type =
    double;
  _step_size_type step_size;
  using _coord_type =
    int32_t;
  _coord_type coord;

  // setters for named parameter idiom
  Type & set__target_pose(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->target_pose = _arg;
    return *this;
  }
  Type & set__step_size(
    const double & _arg)
  {
    this->step_size = _arg;
    return *this;
  }
  Type & set__coord(
    const int32_t & _arg)
  {
    this->coord = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::ServolMove_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::ServolMove_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ServolMove_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ServolMove_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__ServolMove
    std::shared_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__ServolMove
    std::shared_ptr<tl_ros2_interface::msg::ServolMove_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ServolMove_ & other) const
  {
    if (this->target_pose != other.target_pose) {
      return false;
    }
    if (this->step_size != other.step_size) {
      return false;
    }
    if (this->coord != other.coord) {
      return false;
    }
    return true;
  }
  bool operator!=(const ServolMove_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ServolMove_

// alias to use template instance with default allocator
using ServolMove =
  tl_ros2_interface::msg::ServolMove_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__STRUCT_HPP_
