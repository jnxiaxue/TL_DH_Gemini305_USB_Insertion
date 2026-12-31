// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/GetCurrentLineJointSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct GetCurrentLineJointSpeed_Request_
{
  using Type = GetCurrentLineJointSpeed_Request_<ContainerAllocator>;

  explicit GetCurrentLineJointSpeed_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->structure_needs_at_least_one_member = 0;
    }
  }

  explicit GetCurrentLineJointSpeed_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->structure_needs_at_least_one_member = 0;
    }
  }

  // field types and members
  using _structure_needs_at_least_one_member_type =
    uint8_t;
  _structure_needs_at_least_one_member_type structure_needs_at_least_one_member;


  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GetCurrentLineJointSpeed_Request_ & other) const
  {
    if (this->structure_needs_at_least_one_member != other.structure_needs_at_least_one_member) {
      return false;
    }
    return true;
  }
  bool operator!=(const GetCurrentLineJointSpeed_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GetCurrentLineJointSpeed_Request_

// alias to use template instance with default allocator
using GetCurrentLineJointSpeed_Request =
  tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct GetCurrentLineJointSpeed_Response_
{
  using Type = GetCurrentLineJointSpeed_Response_<ContainerAllocator>;

  explicit GetCurrentLineJointSpeed_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
      this->line_speed = 0.0;
    }
  }

  explicit GetCurrentLineJointSpeed_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : message(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
      this->line_speed = 0.0;
    }
  }

  // field types and members
  using _success_type =
    bool;
  _success_type success;
  using _message_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _message_type message;
  using _line_speed_type =
    double;
  _line_speed_type line_speed;
  using _joint_speed_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _joint_speed_type joint_speed;
  using _joint_speed_sync_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _joint_speed_sync_type joint_speed_sync;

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
  Type & set__line_speed(
    const double & _arg)
  {
    this->line_speed = _arg;
    return *this;
  }
  Type & set__joint_speed(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->joint_speed = _arg;
    return *this;
  }
  Type & set__joint_speed_sync(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->joint_speed_sync = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response
    std::shared_ptr<tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GetCurrentLineJointSpeed_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    if (this->line_speed != other.line_speed) {
      return false;
    }
    if (this->joint_speed != other.joint_speed) {
      return false;
    }
    if (this->joint_speed_sync != other.joint_speed_sync) {
      return false;
    }
    return true;
  }
  bool operator!=(const GetCurrentLineJointSpeed_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GetCurrentLineJointSpeed_Response_

// alias to use template instance with default allocator
using GetCurrentLineJointSpeed_Response =
  tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct GetCurrentLineJointSpeed
{
  using Request = tl_ros2_interface::srv::GetCurrentLineJointSpeed_Request;
  using Response = tl_ros2_interface::srv::GetCurrentLineJointSpeed_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__STRUCT_HPP_
