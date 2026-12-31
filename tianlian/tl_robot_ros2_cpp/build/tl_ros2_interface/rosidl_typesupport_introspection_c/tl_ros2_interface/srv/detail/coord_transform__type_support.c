// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:srv/CoordTransform.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/srv/detail/coord_transform__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/srv/detail/coord_transform__functions.h"
#include "tl_ros2_interface/srv/detail/coord_transform__struct.h"


// Include directives for member types
// Member `origin_pos`
// Member `reference_pos`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__srv__CoordTransform_Request__init(message_memory);
}

void tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_fini_function(void * message_memory)
{
  tl_ros2_interface__srv__CoordTransform_Request__fini(message_memory);
}

size_t tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__size_function__CoordTransform_Request__origin_pos(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Request__origin_pos(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_function__CoordTransform_Request__origin_pos(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__fetch_function__CoordTransform_Request__origin_pos(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Request__origin_pos(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__assign_function__CoordTransform_Request__origin_pos(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_function__CoordTransform_Request__origin_pos(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__resize_function__CoordTransform_Request__origin_pos(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

size_t tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__size_function__CoordTransform_Request__reference_pos(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Request__reference_pos(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_function__CoordTransform_Request__reference_pos(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__fetch_function__CoordTransform_Request__reference_pos(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Request__reference_pos(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__assign_function__CoordTransform_Request__reference_pos(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_function__CoordTransform_Request__reference_pos(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__resize_function__CoordTransform_Request__reference_pos(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_member_array[5] = {
  {
    "origin_coord",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Request, origin_coord),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "target_coord",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Request, target_coord),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "form",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Request, form),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "origin_pos",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Request, origin_pos),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__size_function__CoordTransform_Request__origin_pos,  // size() function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Request__origin_pos,  // get_const(index) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_function__CoordTransform_Request__origin_pos,  // get(index) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__fetch_function__CoordTransform_Request__origin_pos,  // fetch(index, &value) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__assign_function__CoordTransform_Request__origin_pos,  // assign(index, value) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__resize_function__CoordTransform_Request__origin_pos  // resize(index) function pointer
  },
  {
    "reference_pos",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Request, reference_pos),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__size_function__CoordTransform_Request__reference_pos,  // size() function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Request__reference_pos,  // get_const(index) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__get_function__CoordTransform_Request__reference_pos,  // get(index) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__fetch_function__CoordTransform_Request__reference_pos,  // fetch(index, &value) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__assign_function__CoordTransform_Request__reference_pos,  // assign(index, value) function pointer
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__resize_function__CoordTransform_Request__reference_pos  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_members = {
  "tl_ros2_interface__srv",  // message namespace
  "CoordTransform_Request",  // message name
  5,  // number of fields
  sizeof(tl_ros2_interface__srv__CoordTransform_Request),
  tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_member_array,  // message members
  tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_type_support_handle = {
  0,
  &tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform_Request)() {
  if (!tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__srv__CoordTransform_Request__rosidl_typesupport_introspection_c__CoordTransform_Request_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif

// already included above
// #include <stddef.h>
// already included above
// #include "tl_ros2_interface/srv/detail/coord_transform__rosidl_typesupport_introspection_c.h"
// already included above
// #include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
// already included above
// #include "rosidl_typesupport_introspection_c/field_types.h"
// already included above
// #include "rosidl_typesupport_introspection_c/identifier.h"
// already included above
// #include "rosidl_typesupport_introspection_c/message_introspection.h"
// already included above
// #include "tl_ros2_interface/srv/detail/coord_transform__functions.h"
// already included above
// #include "tl_ros2_interface/srv/detail/coord_transform__struct.h"


// Include directives for member types
// Member `message`
#include "rosidl_runtime_c/string_functions.h"
// Member `target_pos`
// already included above
// #include "rosidl_runtime_c/primitives_sequence_functions.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__srv__CoordTransform_Response__init(message_memory);
}

void tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_fini_function(void * message_memory)
{
  tl_ros2_interface__srv__CoordTransform_Response__fini(message_memory);
}

size_t tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__size_function__CoordTransform_Response__target_pos(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Response__target_pos(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__get_function__CoordTransform_Response__target_pos(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__fetch_function__CoordTransform_Response__target_pos(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Response__target_pos(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__assign_function__CoordTransform_Response__target_pos(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__get_function__CoordTransform_Response__target_pos(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__resize_function__CoordTransform_Response__target_pos(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_member_array[3] = {
  {
    "success",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_BOOLEAN,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Response, success),  // bytes offset in struct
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
    offsetof(tl_ros2_interface__srv__CoordTransform_Response, message),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "target_pos",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__CoordTransform_Response, target_pos),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__size_function__CoordTransform_Response__target_pos,  // size() function pointer
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__get_const_function__CoordTransform_Response__target_pos,  // get_const(index) function pointer
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__get_function__CoordTransform_Response__target_pos,  // get(index) function pointer
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__fetch_function__CoordTransform_Response__target_pos,  // fetch(index, &value) function pointer
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__assign_function__CoordTransform_Response__target_pos,  // assign(index, value) function pointer
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__resize_function__CoordTransform_Response__target_pos  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_members = {
  "tl_ros2_interface__srv",  // message namespace
  "CoordTransform_Response",  // message name
  3,  // number of fields
  sizeof(tl_ros2_interface__srv__CoordTransform_Response),
  tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_member_array,  // message members
  tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_type_support_handle = {
  0,
  &tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform_Response)() {
  if (!tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__srv__CoordTransform_Response__rosidl_typesupport_introspection_c__CoordTransform_Response_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif

#include "rosidl_runtime_c/service_type_support_struct.h"
// already included above
// #include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
// already included above
// #include "tl_ros2_interface/srv/detail/coord_transform__rosidl_typesupport_introspection_c.h"
// already included above
// #include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/service_introspection.h"

// this is intentionally not const to allow initialization later to prevent an initialization race
static rosidl_typesupport_introspection_c__ServiceMembers tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_members = {
  "tl_ros2_interface__srv",  // service namespace
  "CoordTransform",  // service name
  // these two fields are initialized below on the first access
  NULL,  // request message
  // tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_Request_message_type_support_handle,
  NULL  // response message
  // tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_Response_message_type_support_handle
};

static rosidl_service_type_support_t tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_type_support_handle = {
  0,
  &tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_members,
  get_service_typesupport_handle_function,
};

// Forward declaration of request/response type support functions
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform_Request)();

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform_Response)();

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_service_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform)() {
  if (!tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  rosidl_typesupport_introspection_c__ServiceMembers * service_members =
    (rosidl_typesupport_introspection_c__ServiceMembers *)tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_type_support_handle.data;

  if (!service_members->request_members_) {
    service_members->request_members_ =
      (const rosidl_typesupport_introspection_c__MessageMembers *)
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform_Request)()->data;
  }
  if (!service_members->response_members_) {
    service_members->response_members_ =
      (const rosidl_typesupport_introspection_c__MessageMembers *)
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, CoordTransform_Response)()->data;
  }

  return &tl_ros2_interface__srv__detail__coord_transform__rosidl_typesupport_introspection_c__CoordTransform_service_type_support_handle;
}
