// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/GetJointTemperature.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_TEMPERATURE__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_TEMPERATURE__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct GetJointTemperature_Request_
{
  using Type = GetJointTemperature_Request_<ContainerAllocator>;

  explicit GetJointTemperature_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->structure_needs_at_least_one_member = 0;
    }
  }

  explicit GetJointTemperature_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
    tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Request
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Request
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GetJointTemperature_Request_ & other) const
  {
    if (this->structure_needs_at_least_one_member != other.structure_needs_at_least_one_member) {
      return false;
    }
    return true;
  }
  bool operator!=(const GetJointTemperature_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GetJointTemperature_Request_

// alias to use template instance with default allocator
using GetJointTemperature_Request =
  tl_ros2_interface::srv::GetJointTemperature_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct GetJointTemperature_Response_
{
  using Type = GetJointTemperature_Response_<ContainerAllocator>;

  explicit GetJointTemperature_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit GetJointTemperature_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
  using _temperatures_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _temperatures_type temperatures;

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
  Type & set__temperatures(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->temperatures = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Response
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__GetJointTemperature_Response
    std::shared_ptr<tl_ros2_interface::srv::GetJointTemperature_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GetJointTemperature_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    if (this->temperatures != other.temperatures) {
      return false;
    }
    return true;
  }
  bool operator!=(const GetJointTemperature_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GetJointTemperature_Response_

// alias to use template instance with default allocator
using GetJointTemperature_Response =
  tl_ros2_interface::srv::GetJointTemperature_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct GetJointTemperature
{
  using Request = tl_ros2_interface::srv::GetJointTemperature_Request;
  using Response = tl_ros2_interface::srv::GetJointTemperature_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_TEMPERATURE__STRUCT_HPP_
