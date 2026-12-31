// generated from rosidl_typesupport_introspection_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice

#include "array"
#include "cstddef"
#include "string"
#include "vector"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_interface/macros.h"
#include "tl_ros2_interface/msg/detail/joint_monitor__struct.hpp"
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

void JointMonitor_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::msg::JointMonitor(_init);
}

void JointMonitor_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::msg::JointMonitor *>(message_memory);
  typed_message->~JointMonitor();
}

size_t size_function__JointMonitor__motor_current(const void * untyped_member)
{
  (void)untyped_member;
  return 7;
}

const void * get_const_function__JointMonitor__motor_current(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::array<double, 7> *>(untyped_member);
  return &member[index];
}

void * get_function__JointMonitor__motor_current(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::array<double, 7> *>(untyped_member);
  return &member[index];
}

void fetch_function__JointMonitor__motor_current(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__JointMonitor__motor_current(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__JointMonitor__motor_current(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__JointMonitor__motor_current(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

size_t size_function__JointMonitor__temperature(const void * untyped_member)
{
  (void)untyped_member;
  return 7;
}

const void * get_const_function__JointMonitor__temperature(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::array<double, 7> *>(untyped_member);
  return &member[index];
}

void * get_function__JointMonitor__temperature(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::array<double, 7> *>(untyped_member);
  return &member[index];
}

void fetch_function__JointMonitor__temperature(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__JointMonitor__temperature(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__JointMonitor__temperature(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__JointMonitor__temperature(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

size_t size_function__JointMonitor__joint_voltage(const void * untyped_member)
{
  (void)untyped_member;
  return 7;
}

const void * get_const_function__JointMonitor__joint_voltage(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::array<double, 7> *>(untyped_member);
  return &member[index];
}

void * get_function__JointMonitor__joint_voltage(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::array<double, 7> *>(untyped_member);
  return &member[index];
}

void fetch_function__JointMonitor__joint_voltage(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__JointMonitor__joint_voltage(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__JointMonitor__joint_voltage(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__JointMonitor__joint_voltage(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember JointMonitor_message_member_array[4] = {
  {
    "header",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    ::rosidl_typesupport_introspection_cpp::get_message_type_support_handle<std_msgs::msg::Header>(),  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::JointMonitor, header),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "motor_current",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    7,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::JointMonitor, motor_current),  // bytes offset in struct
    nullptr,  // default value
    size_function__JointMonitor__motor_current,  // size() function pointer
    get_const_function__JointMonitor__motor_current,  // get_const(index) function pointer
    get_function__JointMonitor__motor_current,  // get(index) function pointer
    fetch_function__JointMonitor__motor_current,  // fetch(index, &value) function pointer
    assign_function__JointMonitor__motor_current,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "temperature",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    7,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::JointMonitor, temperature),  // bytes offset in struct
    nullptr,  // default value
    size_function__JointMonitor__temperature,  // size() function pointer
    get_const_function__JointMonitor__temperature,  // get_const(index) function pointer
    get_function__JointMonitor__temperature,  // get(index) function pointer
    fetch_function__JointMonitor__temperature,  // fetch(index, &value) function pointer
    assign_function__JointMonitor__temperature,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "joint_voltage",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    7,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::JointMonitor, joint_voltage),  // bytes offset in struct
    nullptr,  // default value
    size_function__JointMonitor__joint_voltage,  // size() function pointer
    get_const_function__JointMonitor__joint_voltage,  // get_const(index) function pointer
    get_function__JointMonitor__joint_voltage,  // get(index) function pointer
    fetch_function__JointMonitor__joint_voltage,  // fetch(index, &value) function pointer
    assign_function__JointMonitor__joint_voltage,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers JointMonitor_message_members = {
  "tl_ros2_interface::msg",  // message namespace
  "JointMonitor",  // message name
  4,  // number of fields
  sizeof(tl_ros2_interface::msg::JointMonitor),
  JointMonitor_message_member_array,  // message members
  JointMonitor_init_function,  // function to initialize message memory (memory has to be allocated)
  JointMonitor_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t JointMonitor_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &JointMonitor_message_members,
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
get_message_type_support_handle<tl_ros2_interface::msg::JointMonitor>()
{
  return &::tl_ros2_interface::msg::rosidl_typesupport_introspection_cpp::JointMonitor_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, msg, JointMonitor)() {
  return &::tl_ros2_interface::msg::rosidl_typesupport_introspection_cpp::JointMonitor_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif
