// generated from rosidl_generator_cpp/resource/idl__struct.hpp.em
// with input from tl_ros2_interface:srv/Ik.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__IK__STRUCT_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__IK__STRUCT_HPP_

#include <algorithm>
#include <array>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

#include "rosidl_runtime_cpp/bounded_vector.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


// Include directives for member types
// Member 'pose'
#include "tl_ros2_interface/msg/detail/cartesian_pose__struct.hpp"

#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__Ik_Request __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__Ik_Request __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct Ik_Request_
{
  using Type = Ik_Request_<ContainerAllocator>;

  explicit Ik_Request_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : pose(_init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->frame = 0l;
      this->form = 0l;
    }
  }

  explicit Ik_Request_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : pose(_alloc, _init)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->frame = 0l;
      this->form = 0l;
    }
  }

  // field types and members
  using _frame_type =
    int32_t;
  _frame_type frame;
  using _pose_type =
    tl_ros2_interface::msg::CartesianPose_<ContainerAllocator>;
  _pose_type pose;
  using _form_type =
    int32_t;
  _form_type form;
  using _reference_pos_type =
    std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>>;
  _reference_pos_type reference_pos;

  // setters for named parameter idiom
  Type & set__frame(
    const int32_t & _arg)
  {
    this->frame = _arg;
    return *this;
  }
  Type & set__pose(
    const tl_ros2_interface::msg::CartesianPose_<ContainerAllocator> & _arg)
  {
    this->pose = _arg;
    return *this;
  }
  Type & set__form(
    const int32_t & _arg)
  {
    this->form = _arg;
    return *this;
  }
  Type & set__reference_pos(
    const std::vector<double, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<double>> & _arg)
  {
    this->reference_pos = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::Ik_Request_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::Ik_Request_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::Ik_Request_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::Ik_Request_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__Ik_Request
    std::shared_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__Ik_Request
    std::shared_ptr<tl_ros2_interface::srv::Ik_Request_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const Ik_Request_ & other) const
  {
    if (this->frame != other.frame) {
      return false;
    }
    if (this->pose != other.pose) {
      return false;
    }
    if (this->form != other.form) {
      return false;
    }
    if (this->reference_pos != other.reference_pos) {
      return false;
    }
    return true;
  }
  bool operator!=(const Ik_Request_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct Ik_Request_

// alias to use template instance with default allocator
using Ik_Request =
  tl_ros2_interface::srv::Ik_Request_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface


#ifndef _WIN32
# define DEPRECATED__tl_ros2_interface__srv__Ik_Response __attribute__((deprecated))
#else
# define DEPRECATED__tl_ros2_interface__srv__Ik_Response __declspec(deprecated)
#endif

namespace tl_ros2_interface
{

namespace srv
{

// message struct
template<class ContainerAllocator>
struct Ik_Response_
{
  using Type = Ik_Response_<ContainerAllocator>;

  explicit Ik_Response_(rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->status = 0l;
      this->message = "";
      std::fill<typename std::array<double, 7>::iterator, double>(this->joints.begin(), this->joints.end(), 0.0);
    }
  }

  explicit Ik_Response_(const ContainerAllocator & _alloc, rosidl_runtime_cpp::MessageInitialization _init = rosidl_runtime_cpp::MessageInitialization::ALL)
  : message(_alloc),
    joints(_alloc)
  {
    if (rosidl_runtime_cpp::MessageInitialization::ALL == _init ||
      rosidl_runtime_cpp::MessageInitialization::ZERO == _init)
    {
      this->status = 0l;
      this->message = "";
      std::fill<typename std::array<double, 7>::iterator, double>(this->joints.begin(), this->joints.end(), 0.0);
    }
  }

  // field types and members
  using _status_type =
    int32_t;
  _status_type status;
  using _message_type =
    std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>>;
  _message_type message;
  using _joints_type =
    std::array<double, 7>;
  _joints_type joints;

  // setters for named parameter idiom
  Type & set__status(
    const int32_t & _arg)
  {
    this->status = _arg;
    return *this;
  }
  Type & set__message(
    const std::basic_string<char, std::char_traits<char>, typename std::allocator_traits<ContainerAllocator>::template rebind_alloc<char>> & _arg)
  {
    this->message = _arg;
    return *this;
  }
  Type & set__joints(
    const std::array<double, 7> & _arg)
  {
    this->joints = _arg;
    return *this;
  }

  // constant declarations

  // pointer types
  using RawPtr =
    tl_ros2_interface::srv::Ik_Response_<ContainerAllocator> *;
  using ConstRawPtr =
    const tl_ros2_interface::srv::Ik_Response_<ContainerAllocator> *;
  using SharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator>>;
  using ConstSharedPtr =
    std::shared_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator> const>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::Ik_Response_<ContainerAllocator>>>
  using UniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator>, Deleter>;

  using UniquePtr = UniquePtrWithDeleter<>;

  template<typename Deleter = std::default_delete<
      tl_ros2_interface::srv::Ik_Response_<ContainerAllocator>>>
  using ConstUniquePtrWithDeleter =
    std::unique_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator> const, Deleter>;
  using ConstUniquePtr = ConstUniquePtrWithDeleter<>;

  using WeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator>>;
  using ConstWeakPtr =
    std::weak_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator> const>;

  // pointer types similar to ROS 1, use SharedPtr / ConstSharedPtr instead
  // NOTE: Can't use 'using' here because GNU C++ can't parse attributes properly
  typedef DEPRECATED__tl_ros2_interface__srv__Ik_Response
    std::shared_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator>>
    Ptr;
  typedef DEPRECATED__tl_ros2_interface__srv__Ik_Response
    std::shared_ptr<tl_ros2_interface::srv::Ik_Response_<ContainerAllocator> const>
    ConstPtr;

  // comparison operators
  bool operator==(const Ik_Response_ & other) const
  {
    if (this->status != other.status) {
      return false;
    }
    if (this->message != other.message) {
      return false;
    }
    if (this->joints != other.joints) {
      return false;
    }
    return true;
  }
  bool operator!=(const Ik_Response_ & other) const
  {
    return !this->operator==(other);
  }
};  // struct Ik_Response_

// alias to use template instance with default allocator
using Ik_Response =
  tl_ros2_interface::srv::Ik_Response_<std::allocator<void>>;

// constant definitions

}  // namespace srv

}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{

namespace srv
{

struct Ik
{
  using Request = tl_ros2_interface::srv::Ik_Request;
  using Response = tl_ros2_interface::srv::Ik_Response;
};

}  // namespace srv

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__IK__STRUCT_HPP_
