// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/ErrorInfo.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__STRUCT_HPP_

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
# define DEPRECATED__tl_ros2_interface__msg__ErrorInfo __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__ErrorInfo __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct ErrorInfo_
{
  using Type = ErrorInfo_<ContainerAllocator>;

  explicit ErrorInfo_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : header(_init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->message_type = 0l;
      this->message_code = 0l;
      this->message = "";
    }
  }

  explicit ErrorInfo_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : header(_alloc, _init),
    message(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->message_type = 0l;
      this->message_code = 0l;
      this->message = "";
    }
  }

  // field types and members
  using _header_type =
    std_msgs::msg::Header_<ContainerAllocator>;
  _header_type header;
  using _message_type_type =
    int32_t;
  _message_type_type message_type;
  using _message_code_type =
    int32_t;
  _message_code_type message_code;
  using _message_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _message_type message;

  // setters for named parameter idiom
  Type & set__header(
    const std_msgs::msg::Header_<ContainerAllocator> & _arg)
  {
    this->header = _arg;
    return *this;
  }
  Type & set__message_type(
    const int32_t & _arg)
  {
    this->message_type = _arg;
    return *this;
  }
  Type & set__message_code(
    const int32_t & _arg)
  {
    this->message_code = _arg;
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
    tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__ErrorInfo
    std::shared_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__ErrorInfo
    std::shared_ptr<tl_ros2_interface::msg::ErrorInfo_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const ErrorInfo_ & other) const
  {
    if (this->header != other.header) {
      return false;
    }
    if (this->message_type != other.message_type) {
      return false;
    }
    if (this->message_code != other.message_code) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    return true;
  }
  bool operator!=(const ErrorInfo_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct ErrorInfo_

// alias to use template instance with default allocator
using ErrorInfo =
  tl_ros2_interface::msg::ErrorInfo_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__STRUCT_HPP_
