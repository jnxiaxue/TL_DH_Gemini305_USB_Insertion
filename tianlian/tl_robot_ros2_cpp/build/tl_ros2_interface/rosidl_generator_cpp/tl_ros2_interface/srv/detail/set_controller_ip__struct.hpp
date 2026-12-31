// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/SetControllerIP.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct SetControllerIP_Request_
{
  using Type = SetControllerIP_Request_<ContainerAllocator>;

  explicit SetControllerIP_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->name = "";
      this->addr = "";
      this->gateway = "";
      this->dns = "";
    }
  }

  explicit SetControllerIP_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : name(_alloc),
    addr(_alloc),
    gateway(_alloc),
    dns(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->name = "";
      this->addr = "";
      this->gateway = "";
      this->dns = "";
    }
  }

  // field types and members
  using _name_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _name_type name;
  using _addr_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _addr_type addr;
  using _gateway_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _gateway_type gateway;
  using _dns_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _dns_type dns;

  // setters for named parameter idiom
  Type & set__name(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->name = _arg;
    return *this;
  }
  Type & set__addr(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->addr = _arg;
    return *this;
  }
  Type & set__gateway(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->gateway = _arg;
    return *this;
  }
  Type & set__dns(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->dns = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Request
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Request
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const SetControllerIP_Request_ & other) const
  {
    if (this->name != other.name) {
      return false;
    }
    if (this->addr != other.addr) {
      return false;
    }
    if (this->gateway != other.gateway) {
      return false;
    }
    if (this->dns != other.dns) {
      return false;
    }
    return true;
  }
  bool operator!=(const SetControllerIP_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct SetControllerIP_Request_

// alias to use template instance with default allocator
using SetControllerIP_Request =
  tl_ros2_interface::srv::SetControllerIP_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct SetControllerIP_Response_
{
  using Type = SetControllerIP_Response_<ContainerAllocator>;

  explicit SetControllerIP_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit SetControllerIP_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Response
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__SetControllerIP_Response
    std::shared_ptr<tl_ros2_interface::srv::SetControllerIP_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const SetControllerIP_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    return true;
  }
  bool operator!=(const SetControllerIP_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct SetControllerIP_Response_

// alias to use template instance with default allocator
using SetControllerIP_Response =
  tl_ros2_interface::srv::SetControllerIP_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct SetControllerIP
{
  using Request = tl_ros2_interface::srv::SetControllerIP_Request;
  using Response = tl_ros2_interface::srv::SetControllerIP_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__STRUCT_HPP_
