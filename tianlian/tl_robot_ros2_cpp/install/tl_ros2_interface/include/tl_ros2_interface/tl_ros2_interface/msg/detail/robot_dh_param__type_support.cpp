// generated from rosidl_typesupport_introspection_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#include "array"
#include "cstddef"
#include "string"
#include "vector"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_interface/macros.h"
#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.hpp"
#include "rosidl_typesupport_introspection_cpp/field_types.hpp"
#include "rosidl_typesupport_introspection_cpp/identifier.hpp"
#include "rosidl_typesupport_introspection_cpp/message_introspection.hpp"
#include "rosidl_typesupport_introspection_cpp/message_type_support_decl.hpp"
#include "rosidl_typesupport_introspection_cpp/visibility_control.h"

namespace tl_ros2_interface
{

namespace msg
{

namespace rosidl_typesupport_introspection_cpp
{

void RobotDHParam_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::msg::RobotDHParam(_init);
}

void RobotDHParam_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::msg::RobotDHParam *>(message_memory);
  typed_message->~RobotDHParam();
}

size_t size_function__RobotDHParam__alpha(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__RobotDHParam__alpha(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__RobotDHParam__alpha(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__RobotDHParam__alpha(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__RobotDHParam__alpha(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__RobotDHParam__alpha(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__RobotDHParam__alpha(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__RobotDHParam__alpha(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

size_t size_function__RobotDHParam__a(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__RobotDHParam__a(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__RobotDHParam__a(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__RobotDHParam__a(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__RobotDHParam__a(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__RobotDHParam__a(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__RobotDHParam__a(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__RobotDHParam__a(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

size_t size_function__RobotDHParam__theta(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__RobotDHParam__theta(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__RobotDHParam__theta(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__RobotDHParam__theta(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__RobotDHParam__theta(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__RobotDHParam__theta(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__RobotDHParam__theta(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__RobotDHParam__theta(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

size_t size_function__RobotDHParam__d(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__RobotDHParam__d(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__RobotDHParam__d(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__RobotDHParam__d(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__RobotDHParam__d(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__RobotDHParam__d(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__RobotDHParam__d(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__RobotDHParam__d(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember RobotDHParam_message_member_array[6] = {
  {
    "alpha",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::RobotDHParam, alpha),  // bytes offset in struct
    nullptr,  // default value
    size_function__RobotDHParam__alpha,  // size() function pointer
    get_const_function__RobotDHParam__alpha,  // get_const(index) function pointer
    get_function__RobotDHParam__alpha,  // get(index) function pointer
    fetch_function__RobotDHParam__alpha,  // fetch(index, &value) function pointer
    assign_function__RobotDHParam__alpha,  // assign(index, value) function pointer
    resize_function__RobotDHParam__alpha  // resize(index) function pointer
  },
  {
    "a",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::RobotDHParam, a),  // bytes offset in struct
    nullptr,  // default value
    size_function__RobotDHParam__a,  // size() function pointer
    get_const_function__RobotDHParam__a,  // get_const(index) function pointer
    get_function__RobotDHParam__a,  // get(index) function pointer
    fetch_function__RobotDHParam__a,  // fetch(index, &value) function pointer
    assign_function__RobotDHParam__a,  // assign(index, value) function pointer
    resize_function__RobotDHParam__a  // resize(index) function pointer
  },
  {
    "theta",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::RobotDHParam, theta),  // bytes offset in struct
    nullptr,  // default value
    size_function__RobotDHParam__theta,  // size() function pointer
    get_const_function__RobotDHParam__theta,  // get_const(index) function pointer
    get_function__RobotDHParam__theta,  // get(index) function pointer
    fetch_function__RobotDHParam__theta,  // fetch(index, &value) function pointer
    assign_function__RobotDHParam__theta,  // assign(index, value) function pointer
    resize_function__RobotDHParam__theta  // resize(index) function pointer
  },
  {
    "d",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::RobotDHParam, d),  // bytes offset in struct
    nullptr,  // default value
    size_function__RobotDHParam__d,  // size() function pointer
    get_const_function__RobotDHParam__d,  // get_const(index) function pointer
    get_function__RobotDHParam__d,  // get(index) function pointer
    fetch_function__RobotDHParam__d,  // fetch(index, &value) function pointer
    assign_function__RobotDHParam__d,  // assign(index, value) function pointer
    resize_function__RobotDHParam__d  // resize(index) function pointer
  },
  {
    "euler_angle",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::RobotDHParam, euler_angle),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "mounting_angle",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::RobotDHParam, mounting_angle),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers RobotDHParam_message_members = {
  "tl_ros2_interface::msg",  // message namespace
  "RobotDHParam",  // message name
  6,  // number of fields
  sizeof(tl_ros2_interface::msg::RobotDHParam),
  RobotDHParam_message_member_array,  // message members
  RobotDHParam_init_function,  // function to initialize message memory (memory has to be allocated)
  RobotDHParam_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t RobotDHParam_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &RobotDHParam_message_members,
  get_message_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_introspection_cpp

}  // namespace msg

}  // namespace tl_ros2_interface


namespace rosidl_typesupport_introspection_cpp
{

template<>
ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::msg::RobotDHParam>()
{
  return &::tl_ros2_interface::msg::rosidl_typesupport_introspection_cpp::RobotDHParam_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, msg, RobotDHParam)() {
  return &::tl_ros2_interface::msg::rosidl_typesupport_introspection_cpp::RobotDHParam_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif
