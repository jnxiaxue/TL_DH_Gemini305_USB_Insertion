// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:msg/ErrorInfo.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/msg/detail/error_info__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/msg/detail/error_info__functions.h"
#include "tl_ros2_interface/msg/detail/error_info__struct.h"


// Include directives for member types
// Member `header`
#include "std_msgs/msg/header.h"
// Member `header`
#include "std_msgs/msg/detail/header__rosidl_typesupport_introspection_c.h"
// Member `message`
#include "rosidl_runtime_c/string_functions.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__msg__ErrorInfo__init(message_memory);
}

void tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_fini_function(void * message_memory)
{
  tl_ros2_interface__msg__ErrorInfo__fini(message_memory);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_member_array[4] = {
  {
    "header",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message (initialized later)
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ErrorInfo, header),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "message_type",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ErrorInfo, message_type),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "message_code",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ErrorInfo, message_code),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "message",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_STRING,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ErrorInfo, message),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_members = {
  "tl_ros2_interface__msg",  // message namespace
  "ErrorInfo",  // message name
  4,  // number of fields
  sizeof(tl_ros2_interface__msg__ErrorInfo),
  tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_member_array,  // message members
  tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_type_support_handle = {
  0,
  &tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, ErrorInfo)() {
  tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_member_array[0].members_ =
    ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, std_msgs, msg, Header)();
  if (!tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__msg__ErrorInfo__rosidl_typesupport_introspection_c__ErrorInfo_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif
