// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/msg/detail/joint_monitor__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/msg/detail/joint_monitor__functions.h"
#include "tl_ros2_interface/msg/detail/joint_monitor__struct.h"


// Include directives for member types
// Member `header`
#include "std_msgs/msg/header.h"
// Member `header`
#include "std_msgs/msg/detail/header__rosidl_typesupport_introspection_c.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__msg__JointMonitor__init(message_memory);
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_fini_function(void * message_memory)
{
  tl_ros2_interface__msg__JointMonitor__fini(message_memory);
}

size_t tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__size_function__JointMonitor__motor_current(
  const void * untyped_member)
{
  (void)untyped_member;
  return 7;
}

const void * tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__motor_current(
  const void * untyped_member, size_t index)
{
  const double * member =
    (const double *)(untyped_member);
  return &member[index];
}

void * tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__motor_current(
  void * untyped_member, size_t index)
{
  double * member =
    (double *)(untyped_member);
  return &member[index];
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__fetch_function__JointMonitor__motor_current(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__motor_current(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__assign_function__JointMonitor__motor_current(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__motor_current(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

size_t tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__size_function__JointMonitor__temperature(
  const void * untyped_member)
{
  (void)untyped_member;
  return 7;
}

const void * tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__temperature(
  const void * untyped_member, size_t index)
{
  const double * member =
    (const double *)(untyped_member);
  return &member[index];
}

void * tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__temperature(
  void * untyped_member, size_t index)
{
  double * member =
    (double *)(untyped_member);
  return &member[index];
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__fetch_function__JointMonitor__temperature(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__temperature(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__assign_function__JointMonitor__temperature(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__temperature(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

size_t tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__size_function__JointMonitor__joint_voltage(
  const void * untyped_member)
{
  (void)untyped_member;
  return 7;
}

const void * tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__joint_voltage(
  const void * untyped_member, size_t index)
{
  const double * member =
    (const double *)(untyped_member);
  return &member[index];
}

void * tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__joint_voltage(
  void * untyped_member, size_t index)
{
  double * member =
    (double *)(untyped_member);
  return &member[index];
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__fetch_function__JointMonitor__joint_voltage(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__joint_voltage(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__assign_function__JointMonitor__joint_voltage(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__joint_voltage(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_member_array[4] = {
  {
    "header",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message (initialized later)
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__JointMonitor, header),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "motor_current",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    7,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__JointMonitor, motor_current),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__size_function__JointMonitor__motor_current,  // size() function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__motor_current,  // get_const(index) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__motor_current,  // get(index) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__fetch_function__JointMonitor__motor_current,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__assign_function__JointMonitor__motor_current,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "temperature",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    7,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__JointMonitor, temperature),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__size_function__JointMonitor__temperature,  // size() function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__temperature,  // get_const(index) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__temperature,  // get(index) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__fetch_function__JointMonitor__temperature,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__assign_function__JointMonitor__temperature,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "joint_voltage",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    7,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__JointMonitor, joint_voltage),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__size_function__JointMonitor__joint_voltage,  // size() function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_const_function__JointMonitor__joint_voltage,  // get_const(index) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__get_function__JointMonitor__joint_voltage,  // get(index) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__fetch_function__JointMonitor__joint_voltage,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__assign_function__JointMonitor__joint_voltage,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_members = {
  "tl_ros2_interface__msg",  // message namespace
  "JointMonitor",  // message name
  4,  // number of fields
  sizeof(tl_ros2_interface__msg__JointMonitor),
  tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_member_array,  // message members
  tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_type_support_handle = {
  0,
  &tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, JointMonitor)() {
  tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_member_array[0].members_ =
    ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, std_msgs, msg, Header)();
  if (!tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__msg__JointMonitor__rosidl_typesupport_introspection_c__JointMonitor_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif
