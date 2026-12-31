// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/msg/detail/move_command__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/msg/detail/move_command__functions.h"
#include "tl_ros2_interface/msg/detail/move_command__struct.h"


#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__msg__MoveCommand__init(message_memory);
}

void tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_fini_function(void * message_memory)
{
  tl_ros2_interface__msg__MoveCommand__fini(message_memory);
}

size_t tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__size_function__MoveCommand__target_pos_value(
  const void * untyped_member)
{
  (void)untyped_member;
  return 14;
}

const void * tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__get_const_function__MoveCommand__target_pos_value(
  const void * untyped_member, size_t index)
{
  const double * member =
    (const double *)(untyped_member);
  return &member[index];
}

void * tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__get_function__MoveCommand__target_pos_value(
  void * untyped_member, size_t index)
{
  double * member =
    (double *)(untyped_member);
  return &member[index];
}

void tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__fetch_function__MoveCommand__target_pos_value(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__get_const_function__MoveCommand__target_pos_value(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__assign_function__MoveCommand__target_pos_value(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__get_function__MoveCommand__target_pos_value(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_member_array[10] = {
  {
    "target_pos_value",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    14,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, target_pos_value),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__size_function__MoveCommand__target_pos_value,  // size() function pointer
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__get_const_function__MoveCommand__target_pos_value,  // get_const(index) function pointer
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__get_function__MoveCommand__target_pos_value,  // get(index) function pointer
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__fetch_function__MoveCommand__target_pos_value,  // fetch(index, &value) function pointer
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__assign_function__MoveCommand__target_pos_value,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "coord",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, coord),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "velocity",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, velocity),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "velocity_sync",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, velocity_sync),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "acc",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, acc),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "dec",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, dec),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "pl",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, pl),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "tool_num",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, tool_num),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "user_num",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, user_num),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "para_sync",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_BOOLEAN,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__MoveCommand, para_sync),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_members = {
  "tl_ros2_interface__msg",  // message namespace
  "MoveCommand",  // message name
  10,  // number of fields
  sizeof(tl_ros2_interface__msg__MoveCommand),
  tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_member_array,  // message members
  tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_type_support_handle = {
  0,
  &tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, MoveCommand)() {
  if (!tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__msg__MoveCommand__rosidl_typesupport_introspection_c__MoveCommand_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif
