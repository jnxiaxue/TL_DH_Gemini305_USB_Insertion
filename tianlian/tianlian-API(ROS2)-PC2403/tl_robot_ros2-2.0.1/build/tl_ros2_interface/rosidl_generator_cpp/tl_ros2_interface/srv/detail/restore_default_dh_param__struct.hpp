// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/RestoreDefaultDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__RESTORE_DEFAULT_DH_PARAM__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__RESTORE_DEFAULT_DH_PARAM__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct RestoreDefaultDHParam_Request_
{
  using Type = RestoreDefaultDHParam_Request_<ContainerAllocator>;

  explicit RestoreDefaultDHParam_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->robot_num = 0l;
    }
  }

  explicit RestoreDefaultDHParam_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_alloc;
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->robot_num = 0l;
    }
  }

  // field types and members
  using _robot_num_type =
    int32_t;
  _robot_num_type robot_num;

  // setters for named parameter idiom
  Type & set__robot_num(
    const int32_t & _arg)
  {
    this->robot_num = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Request
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Request
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const RestoreDefaultDHParam_Request_ & other) const
  {
    if (this->robot_num != other.robot_num) {
      return false;
    }
    return true;
  }
  bool operator!=(const RestoreDefaultDHParam_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct RestoreDefaultDHParam_Request_

// alias to use template instance with default allocator
using RestoreDefaultDHParam_Request =
  tl_ros2_interface::srv::RestoreDefaultDHParam_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct RestoreDefaultDHParam_Response_
{
  using Type = RestoreDefaultDHParam_Response_<ContainerAllocator>;

  explicit RestoreDefaultDHParam_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit RestoreDefaultDHParam_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
    tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Response
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__RestoreDefaultDHParam_Response
    std::shared_ptr<tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const RestoreDefaultDHParam_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    return true;
  }
  bool operator!=(const RestoreDefaultDHParam_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct RestoreDefaultDHParam_Response_

// alias to use template instance with default allocator
using RestoreDefaultDHParam_Response =
  tl_ros2_interface::srv::RestoreDefaultDHParam_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct RestoreDefaultDHParam
{
  using Request = tl_ros2_interface::srv::RestoreDefaultDHParam_Request;
  using Response = tl_ros2_interface::srv::RestoreDefaultDHParam_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__RESTORE_DEFAULT_DH_PARAM__STRUCT_HPP_
