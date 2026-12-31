// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/ModbusRead.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


// Include directives for member types
// Member 'master_param'
#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.hpp"

#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__ModbusRead_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__ModbusRead_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct ModbusRead_Request_
{
  using Type = ModbusRead_Request_<ContainerAllocator>;

  explicit ModbusRead_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : master_param(_init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->master_id = 0l;
      this->addr = 0l;
      this->quantity = 0l;
    }
  }

  explicit ModbusRead_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : master_param(_alloc, _init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->master_id = 0l;
      this->addr = 0l;
      this->quantity = 0l;
    }
  }

  // field types and members
  using _master_id_type =
    int32_t;
  _master_id_type master_id;
  using _addr_type =
    int32_t;
  _addr_type addr;
  using _quantity_type =
    int32_t;
  _quantity_type quantity;
  using _master_param_type =
    tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator>;
  _master_param_type master_param;

  // setters for named parameter idiom
  Type & set__master_id(
    const int32_t & _arg)
  {
    this->master_id = _arg;
    return *this;
  }
  Type & set__addr(
    const int32_t & _arg)
  {
    this->addr = _arg;
    return *this;
  }
  Type & set__quantity(
    const int32_t & _arg)
  {
    this->quantity = _arg;
    return *this;
  }
  Type & set__master_param(
    const tl_ros2_interface::msg::ModbusMasterParam_<ContainerAllocator> & _arg)
  {
    this->master_param = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__ModbusRead_Request
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__ModbusRead_Request
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ModbusRead_Request_ & other) const
  {
    if (this->master_id != other.master_id) {
      return false;
    }
    if (this->addr != other.addr) {
      return false;
    }
    if (this->quantity != other.quantity) {
      return false;
    }
    if (this->master_param != other.master_param) {
      return false;
    }
    return true;
  }
  bool operator!=(const ModbusRead_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ModbusRead_Request_

// alias to use template instance with default allocator
using ModbusRead_Request =
  tl_ros2_interface::srv::ModbusRead_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__ModbusRead_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__ModbusRead_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct ModbusRead_Response_
{
  using Type = ModbusRead_Response_<ContainerAllocator>;

  explicit ModbusRead_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit ModbusRead_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : message(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  // field types and members
  using _success_type =
    bool;
  _success_type success;
  using _message_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _message_type message;
  using _data_type =
    std::vector<int32_t, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<int32_t>>;
  _data_type data;

  // setters for named parameter idiom
  Type & set__success(
    const bool & _arg)
  {
    this->success = _arg;
    return *this;
  }
  Type & set__message(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->message = _arg;
    return *this;
  }
  Type & set__data(
    const std::vector<int32_t, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<int32_t>> & _arg)
  {
    this->data = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__ModbusRead_Response
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__ModbusRead_Response
    std::shared_ptr<tl_ros2_interface::srv::ModbusRead_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ModbusRead_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    if (this->data != other.data) {
      return false;
    }
    return true;
  }
  bool operator!=(const ModbusRead_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ModbusRead_Response_

// alias to use template instance with default allocator
using ModbusRead_Response =
  tl_ros2_interface::srv::ModbusRead_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct ModbusRead
{
  using Request = tl_ros2_interface::srv::ModbusRead_Request;
  using Response = tl_ros2_interface::srv::ModbusRead_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_READ__STRUCT_HPP_
