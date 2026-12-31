// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


// Include directives for member types
// Member 'tcp'
#include "tl_ros2_interface/msg/detail/modbus_tcp_param__struct.hpp"
// Member 'rtu'
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__struct.hpp"

#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__ModbusMasterParam __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__ModbusMasterParam __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct ModbusMasterParam_
{
  using Type = ModbusMasterParam_<ContainerAllocator>;

  explicit ModbusMasterParam_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : tcp(_init),
    rtu(_init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->type = "";
      this->start_addr = false;
    }
  }

  explicit ModbusMasterParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : type(_alloc),
    tcp(_alloc, _init),
    rtu(_alloc, _init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->type = "";
      this->start_addr = false;
    }
  }

  // field types and members
  using _type_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _type_type type;
  using _start_addr_type =
    bool;
  _start_addr_type start_addr;
  using _tcp_type =
    tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator>;
  _tcp_type tcp;
  using _rtu_type =
    tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>;
  _rtu_type rtu;

  // setters for named parameter idiom
  Type & set__type(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->type = _arg;
    return *this;
  }
  Type & set__start_addr(
    const bool & _arg)
  {
    this->start_addr = _arg;
    return *this;
  }
  Type & set__tcp(
    const tl_ros2_interface::msg::ModbusTCPParam_<ContainerAllocator> & _arg)
  {
    this->tcp = _arg;
    return *this;
  }
  Type & set__rtu(
    const tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> & _arg)
  {
    this->rtu = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__ModbusMasterParam
    std::shared_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__ModbusMasterParam
    std::shared_ptr<tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ModbusMasterParam_ & other) const
  {
    if (this->type != other.type) {
      return false;
    }
    if (this->start_addr != other.start_addr) {
      return false;
    }
    if (this->tcp != other.tcp) {
      return false;
    }
    if (this->rtu != other.rtu) {
      return false;
    }
    return true;
  }
  bool operator!=(const ModbusMasterParam_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ModbusMasterParam_

// alias to use template instance with default allocator
using ModbusMasterParam =
  tl_ros2_interface::msg::ModbusMasterParam_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__STRUCT_HPP_
