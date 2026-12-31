// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__MoveCommand __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__MoveCommand __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct MoveCommand_
{
  using Type = MoveCommand_<ContainerAllocator>;

  explicit MoveCommand_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->target_pos_name = "";
      this->target_pos_type = 0l;
      this->coord = 0l;
      this->velocity = 0.0;
      this->velocity_sync = 0.0;
      this->acc = 0.0;
      this->dec = 0.0;
      this->pl = 0l;
      this->time = 0l;
      this->tool_num = 0l;
      this->user_num = 0l;
      this->posidtype = 0l;
      this->configuration = 0l;
      this->spin = 0l;
      this->para_sync = false;
    }
  }

  explicit MoveCommand_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : target_pos_name(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->target_pos_name = "";
      this->target_pos_type = 0l;
      this->coord = 0l;
      this->velocity = 0.0;
      this->velocity_sync = 0.0;
      this->acc = 0.0;
      this->dec = 0.0;
      this->pl = 0l;
      this->time = 0l;
      this->tool_num = 0l;
      this->user_num = 0l;
      this->posidtype = 0l;
      this->configuration = 0l;
      this->spin = 0l;
      this->para_sync = false;
    }
  }

  // field types and members
  using _target_pos_value_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _target_pos_value_type target_pos_value;
  using _target_pos_name_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _target_pos_name_type target_pos_name;
  using _target_pos_type_type =
    int32_t;
  _target_pos_type_type target_pos_type;
  using _coord_type =
    int32_t;
  _coord_type coord;
  using _velocity_type =
    double;
  _velocity_type velocity;
  using _velocity_sync_type =
    double;
  _velocity_sync_type velocity_sync;
  using _acc_type =
    double;
  _acc_type acc;
  using _dec_type =
    double;
  _dec_type dec;
  using _pl_type =
    int32_t;
  _pl_type pl;
  using _time_type =
    int32_t;
  _time_type time;
  using _tool_num_type =
    int32_t;
  _tool_num_type tool_num;
  using _user_num_type =
    int32_t;
  _user_num_type user_num;
  using _posidtype_type =
    int32_t;
  _posidtype_type posidtype;
  using _configuration_type =
    int32_t;
  _configuration_type configuration;
  using _spin_type =
    int32_t;
  _spin_type spin;
  using _para_sync_type =
    bool;
  _para_sync_type para_sync;

  // setters for named parameter idiom
  Type & set__target_pos_value(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->target_pos_value = _arg;
    return *this;
  }
  Type & set__target_pos_name(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->target_pos_name = _arg;
    return *this;
  }
  Type & set__target_pos_type(
    const int32_t & _arg)
  {
    this->target_pos_type = _arg;
    return *this;
  }
  Type & set__coord(
    const int32_t & _arg)
  {
    this->coord = _arg;
    return *this;
  }
  Type & set__velocity(
    const double & _arg)
  {
    this->velocity = _arg;
    return *this;
  }
  Type & set__velocity_sync(
    const double & _arg)
  {
    this->velocity_sync = _arg;
    return *this;
  }
  Type & set__acc(
    const double & _arg)
  {
    this->acc = _arg;
    return *this;
  }
  Type & set__dec(
    const double & _arg)
  {
    this->dec = _arg;
    return *this;
  }
  Type & set__pl(
    const int32_t & _arg)
  {
    this->pl = _arg;
    return *this;
  }
  Type & set__time(
    const int32_t & _arg)
  {
    this->time = _arg;
    return *this;
  }
  Type & set__tool_num(
    const int32_t & _arg)
  {
    this->tool_num = _arg;
    return *this;
  }
  Type & set__user_num(
    const int32_t & _arg)
  {
    this->user_num = _arg;
    return *this;
  }
  Type & set__posidtype(
    const int32_t & _arg)
  {
    this->posidtype = _arg;
    return *this;
  }
  Type & set__configuration(
    const int32_t & _arg)
  {
    this->configuration = _arg;
    return *this;
  }
  Type & set__spin(
    const int32_t & _arg)
  {
    this->spin = _arg;
    return *this;
  }
  Type & set__para_sync(
    const bool & _arg)
  {
    this->para_sync = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__MoveCommand
    std::shared_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__MoveCommand
    std::shared_ptr<tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const MoveCommand_ & other) const
  {
    if (this->target_pos_value != other.target_pos_value) {
      return false;
    }
    if (this->target_pos_name != other.target_pos_name) {
      return false;
    }
    if (this->target_pos_type != other.target_pos_type) {
      return false;
    }
    if (this->coord != other.coord) {
      return false;
    }
    if (this->velocity != other.velocity) {
      return false;
    }
    if (this->velocity_sync != other.velocity_sync) {
      return false;
    }
    if (this->acc != other.acc) {
      return false;
    }
    if (this->dec != other.dec) {
      return false;
    }
    if (this->pl != other.pl) {
      return false;
    }
    if (this->time != other.time) {
      return false;
    }
    if (this->tool_num != other.tool_num) {
      return false;
    }
    if (this->user_num != other.user_num) {
      return false;
    }
    if (this->posidtype != other.posidtype) {
      return false;
    }
    if (this->configuration != other.configuration) {
      return false;
    }
    if (this->spin != other.spin) {
      return false;
    }
    if (this->para_sync != other.para_sync) {
      return false;
    }
    return true;
  }
  bool operator!=(const MoveCommand_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct MoveCommand_

// alias to use template instance with default allocator
using MoveCommand =
  tl_ros2_interface::msg::MoveCommand_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__STRUCT_HPP_
