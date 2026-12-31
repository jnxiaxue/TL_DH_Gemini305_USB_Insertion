// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/GetAllJobFileName.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ALL_JOB_FILE_NAME__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ALL_JOB_FILE_NAME__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct GetAllJobFileName_Request_
{
  using Type = GetAllJobFileName_Request_<ContainerAllocator>;

  explicit GetAllJobFileName_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->structure_needs_at_least_one_member = 0;
    }
  }

  explicit GetAllJobFileName_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
    tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Request
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Request
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GetAllJobFileName_Request_ & other) const
  {
    if (this->structure_needs_at_least_one_member != other.structure_needs_at_least_one_member) {
      return false;
    }
    return true;
  }
  bool operator!=(const GetAllJobFileName_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GetAllJobFileName_Request_

// alias to use template instance with default allocator
using GetAllJobFileName_Request =
  tl_ros2_interface::srv::GetAllJobFileName_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


// Include directives for member types
// Member 'robots_file'
#include "tl_ros2_interface/msg/detail/job_file_name__struct.hpp"

#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct GetAllJobFileName_Response_
{
  using Type = GetAllJobFileName_Response_<ContainerAllocator>;

  explicit GetAllJobFileName_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->success = false;
      this->message = "";
    }
  }

  explicit GetAllJobFileName_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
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
  using _robots_file_type =
    std::vector<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>>;
  _robots_file_type robots_file;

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
  Type & set__robots_file(
    const std::vector<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>> & _arg)
  {
    this->robots_file = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Response
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__GetAllJobFileName_Response
    std::shared_ptr<tl_ros2_interface::srv::GetAllJobFileName_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const GetAllJobFileName_Response_ & other) const
  {
    if (this->success != other.success) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    if (this->robots_file != other.robots_file) {
      return false;
    }
    return true;
  }
  bool operator!=(const GetAllJobFileName_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct GetAllJobFileName_Response_

// alias to use template instance with default allocator
using GetAllJobFileName_Response =
  tl_ros2_interface::srv::GetAllJobFileName_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct GetAllJobFileName
{
  using Request = tl_ros2_interface::srv::GetAllJobFileName_Request;
  using Response = tl_ros2_interface::srv::GetAllJobFileName_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ALL_JOB_FILE_NAME__STRUCT_HPP_
