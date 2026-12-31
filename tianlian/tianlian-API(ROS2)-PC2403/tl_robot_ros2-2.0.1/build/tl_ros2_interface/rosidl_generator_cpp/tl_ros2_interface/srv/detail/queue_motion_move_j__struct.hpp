// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/QueueMotionMoveJ.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__QUEUE_MOTION_MOVE_J__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__QUEUE_MOTION_MOVE_J__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


// Include directives for member types
// Member 'cmd'
#include "tl_ros2_interface/msg/detail/move_command__struct.hpp"

#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct QueueMotionMoveJ_Request_
{
  using Type = QueueMotionMoveJ_Request_<ContainerAllocator>;

  explicit QueueMotionMoveJ_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : cmd(_init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->is_continue = false;
    }
  }

  explicit QueueMotionMoveJ_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : cmd(_alloc, _init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->is_continue = false;
    }
  }

  // field types and members
  using _is_continue_type =
    bool;
  _is_continue_type is_continue;
  using _cmd_type =
    tl_ros2_interface::msg::MoveCommand_<ContainerAllocator>;
  _cmd_type cmd;

  // setters for named parameter idiom
  Type & set__is_continue(
    const bool & _arg)
  {
    this->is_continue = _arg;
    return *this;
  }
  Type & set__cmd(
    const tl_ros2_interface::msg::MoveCommand_<ContainerAllocator> & _arg)
  {
    this->cmd = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Request
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Request
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const QueueMotionMoveJ_Request_ & other) const
  {
    if (this->is_continue != other.is_continue) {
      return false;
    }
    if (this->cmd != other.cmd) {
      return false;
    }
    return true;
  }
  bool operator!=(const QueueMotionMoveJ_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct QueueMotionMoveJ_Request_

// alias to use template instance with default allocator
using QueueMotionMoveJ_Request =
  tl_ros2_interface::srv::QueueMotionMoveJ_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct QueueMotionMoveJ_Response_
{
  using Type = QueueMotionMoveJ_Response_<ContainerAllocator>;

  explicit QueueMotionMoveJ_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit QueueMotionMoveJ_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
    tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Response
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__QueueMotionMoveJ_Response
    std::shared_ptr<tl_ros2_interface::srv::QueueMotionMoveJ_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const QueueMotionMoveJ_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    return true;
  }
  bool operator!=(const QueueMotionMoveJ_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct QueueMotionMoveJ_Response_

// alias to use template instance with default allocator
using QueueMotionMoveJ_Response =
  tl_ros2_interface::srv::QueueMotionMoveJ_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct QueueMotionMoveJ
{
  using Request = tl_ros2_interface::srv::QueueMotionMoveJ_Request;
  using Response = tl_ros2_interface::srv::QueueMotionMoveJ_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__QUEUE_MOTION_MOVE_J__STRUCT_HPP_
