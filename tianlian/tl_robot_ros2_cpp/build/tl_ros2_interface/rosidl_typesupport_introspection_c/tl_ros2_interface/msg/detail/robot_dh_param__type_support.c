// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/msg/detail/robot_dh_param__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/msg/detail/robot_dh_param__functions.h"
#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.h"


// Include directives for member types
// Member `alpha`
// Member `a`
// Member `theta`
// Member `d`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__msg__RobotDHParam__init(message_memory);
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_fini_function(void * message_memory)
{
  tl_ros2_interface__msg__RobotDHParam__fini(message_memory);
}

size_t tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__alpha(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__alpha(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__alpha(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__alpha(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__alpha(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__alpha(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__alpha(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__alpha(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

size_t tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__a(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__a(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__a(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__a(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__a(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__a(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__a(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__a(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

size_t tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__theta(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__theta(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__theta(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__theta(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__theta(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__theta(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__theta(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__theta(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

size_t tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__d(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__d(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__d(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__d(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__d(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__d(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__d(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__d(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_member_array[6] = {
  {
    "alpha",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__RobotDHParam, alpha),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__alpha,  // size() function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__alpha,  // get_const(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__alpha,  // get(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__alpha,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__alpha,  // assign(index, value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__alpha  // resize(index) function pointer
  },
  {
    "a",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__RobotDHParam, a),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__a,  // size() function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__a,  // get_const(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__a,  // get(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__a,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__a,  // assign(index, value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__a  // resize(index) function pointer
  },
  {
    "theta",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__RobotDHParam, theta),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__theta,  // size() function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__theta,  // get_const(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__theta,  // get(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__theta,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__theta,  // assign(index, value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__theta  // resize(index) function pointer
  },
  {
    "d",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__RobotDHParam, d),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__size_function__RobotDHParam__d,  // size() function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_const_function__RobotDHParam__d,  // get_const(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__get_function__RobotDHParam__d,  // get(index) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__fetch_function__RobotDHParam__d,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__assign_function__RobotDHParam__d,  // assign(index, value) function pointer
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__resize_function__RobotDHParam__d  // resize(index) function pointer
  },
  {
    "euler_angle",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__RobotDHParam, euler_angle),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "mounting_angle",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__RobotDHParam, mounting_angle),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_members = {
  "tl_ros2_interface__msg",  // message namespace
  "RobotDHParam",  // message name
  6,  // number of fields
  sizeof(tl_ros2_interface__msg__RobotDHParam),
  tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_member_array,  // message members
  tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_type_support_handle = {
  0,
  &tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, RobotDHParam)() {
  if (!tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__msg__RobotDHParam__rosidl_typesupport_introspection_c__RobotDHParam_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif
