// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/ModbusRTUParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__ModbusRTUParam __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__ModbusRTUParam __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct ModbusRTUParam_
{
  using Type = ModbusRTUParam_<ContainerAllocator>;

  explicit ModbusRTUParam_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->slave_id = 0l;
      this->port = 0l;
      this->baudrate = 0l;
      this->data_bit = 0l;
      this->stop_bit = 0l;
      this->check_bit = "";
    }
  }

  explicit ModbusRTUParam_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : check_bit(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->slave_id = 0l;
      this->port = 0l;
      this->baudrate = 0l;
      this->data_bit = 0l;
      this->stop_bit = 0l;
      this->check_bit = "";
    }
  }

  // field types and members
  using _slave_id_type =
    int32_t;
  _slave_id_type slave_id;
  using _port_type =
    int32_t;
  _port_type port;
  using _baudrate_type =
    int32_t;
  _baudrate_type baudrate;
  using _data_bit_type =
    int32_t;
  _data_bit_type data_bit;
  using _stop_bit_type =
    int32_t;
  _stop_bit_type stop_bit;
  using _check_bit_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _check_bit_type check_bit;

  // setters for named parameter idiom
  Type & set__slave_id(
    const int32_t & _arg)
  {
    this->slave_id = _arg;
    return *this;
  }
  Type & set__port(
    const int32_t & _arg)
  {
    this->port = _arg;
    return *this;
  }
  Type & set__baudrate(
    const int32_t & _arg)
  {
    this->baudrate = _arg;
    return *this;
  }
  Type & set__data_bit(
    const int32_t & _arg)
  {
    this->data_bit = _arg;
    return *this;
  }
  Type & set__stop_bit(
    const int32_t & _arg)
  {
    this->stop_bit = _arg;
    return *this;
  }
  Type & set__check_bit(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->check_bit = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__ModbusRTUParam
    std::shared_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__ModbusRTUParam
    std::shared_ptr<tl_ros2_interface::msg::ModbusRTUParam_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ModbusRTUParam_ & other) const
  {
    if (this->slave_id != other.slave_id) {
      return false;
    }
    if (this->port != other.port) {
      return false;
    }
    if (this->baudrate != other.baudrate) {
      return false;
    }
    if (this->data_bit != other.data_bit) {
      return false;
    }
    if (this->stop_bit != other.stop_bit) {
      return false;
    }
    if (this->check_bit != other.check_bit) {
      return false;
    }
    return true;
  }
  bool operator!=(const ModbusRTUParam_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ModbusRTUParam_

// alias to use template instance with default allocator
using ModbusRTUParam =
  tl_ros2_interface::msg::ModbusRTUParam_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__STRUCT_HPP_
