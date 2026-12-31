// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:msg/JobFileName.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__STRUCT_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__msg__JobFileName __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__msg__JobFileName __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace msg
{

// message struct
template<class ContainerAllocator>
struct JobFileName_
{
  using Type = JobFileName_<ContainerAllocator>;

  explicit JobFileName_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_init;
  }

  explicit JobFileName_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    (void)_init;
    (void)_alloc;
  }

  // field types and members
  using _file_name_type =
    std::vector<std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>>>;
  _file_name_type file_name;

  // setters for named parameter idiom
  Type & set__file_name(
    const std::vector<std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>>> & _arg)
  {
    this->file_name = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::msg::JobFileName_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::msg::JobFileName_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__msg__JobFileName
    std::shared_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__msg__JobFileName
    std::shared_ptr<tl_ros2_interface::msg::JobFileName_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const JobFileName_ & other) const
  {
    if (this->file_name != other.file_name) {
      return false;
    }
    return true;
  }
  bool operator!=(const JobFileName_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct JobFileName_

// alias to use template instance with default allocator
using JobFileName =
  tl_ros2_interface::msg::JobFileName_<std::allocator<void>>;

// constant definitions

}  // namespace msg

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__STRUCT_HPP_
