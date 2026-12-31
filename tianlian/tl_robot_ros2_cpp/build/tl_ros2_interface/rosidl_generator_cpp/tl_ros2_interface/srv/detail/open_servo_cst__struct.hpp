// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/OpenServoCst.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct OpenServoCst_Request_
{
  using Type = OpenServoCst_Request_<ContainerAllocator>;

  explicit OpenServoCst_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->disable_gravity_compensation = false;
    }
  }

  explicit OpenServoCst_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->disable_gravity_compensation = false;
    }
  }

  // field types and members
  using _disable_gravity_compensation_type =
    bool;
  _disable_gravity_compensation_type disable_gravity_compensation;

  // setters for named parameter idiom
  Type & set__disable_gravity_compensation(
    const bool & _arg)
  {
    this->disable_gravity_compensation = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Request
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Request
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const OpenServoCst_Request_ & other) const
  {
    if (this->disable_gravity_compensation != other.disable_gravity_compensation) {
      return false;
    }
    return true;
  }
  bool operator!=(const OpenServoCst_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct OpenServoCst_Request_

// alias to use template instance with default allocator
using OpenServoCst_Request =
  tl_ros2_interface::srv::OpenServoCst_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct OpenServoCst_Response_
{
  using Type = OpenServoCst_Response_<ContainerAllocator>;

  explicit OpenServoCst_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit OpenServoCst_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
    tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Response
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__OpenServoCst_Response
    std::shared_ptr<tl_ros2_interface::srv::OpenServoCst_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const OpenServoCst_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    return true;
  }
  bool operator!=(const OpenServoCst_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct OpenServoCst_Response_

// alias to use template instance with default allocator
using OpenServoCst_Response =
  tl_ros2_interface::srv::OpenServoCst_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct OpenServoCst
{
  using Request = tl_ros2_interface::srv::OpenServoCst_Request;
  using Response = tl_ros2_interface::srv::OpenServoCst_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__STRUCT_HPP_
