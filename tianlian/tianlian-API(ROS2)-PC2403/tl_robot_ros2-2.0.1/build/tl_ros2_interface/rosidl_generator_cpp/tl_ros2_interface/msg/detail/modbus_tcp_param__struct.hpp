// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/ModbusTCPParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__ModbusTCPParam __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__ModbusTCPParam __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct ModbusTCPParam_
{
  using Type = ModbusTCPParam_<ContainerAllocator>;

  explicit ModbusTCPParam_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->ip = "";
      this->port = 0l;
    }
  }

  explicit ModbusTCPParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : ip(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->ip = "";
      this->port = 0l;
    }
  }

  // field types and members
  using _ip_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _ip_type ip;
  using _port_type =
    int32_t;
  _port_type port;

  // setters for named parameter idiom
  Type & set__ip(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->ip = _arg;
    return *this;
  }
  Type & set__port(
    const int32_t & _arg)
  {
    this->port = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__ModbusTCPParam
    std::shared_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__ModbusTCPParam
    std::shared_ptr<tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ModbusTCPParam_ & other) const
  {
    if (this->ip != other.ip) {
      return false;
    }
    if (this->port != other.port) {
      return false;
    }
    return true;
  }
  bool operator!=(const ModbusTCPParam_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ModbusTCPParam_

// alias to use template instance with default allocator
using ModbusTCPParam =
  tl_ros2_interface::msg::ModbusTCPParam_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__STRUCT_HPP_
