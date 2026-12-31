// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:srv/Fk.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/srv/detail/fk__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/srv/detail/fk__functions.h"
#include "tl_ros2_interface/srv/detail/fk__struct.h"


// Include directives for member types
// Member `joints`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__srv__Fk_Request__init(message_memory);
}

void tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_fini_function(void * message_memory)
{
  tl_ros2_interface__srv__Fk_Request__fini(message_memory);
}

size_t tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__size_function__Fk_Request__joints(
  const void * untyped_member)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return member->size;
}

const void * tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__get_const_function__Fk_Request__joints(
  const void * untyped_member, size_t index)
{
  const rosidl_runtime_c__double__Sequence * member =
    (const rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void * tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__get_function__Fk_Request__joints(
  void * untyped_member, size_t index)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  return &member->data[index];
}

void tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__fetch_function__Fk_Request__joints(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const double * item =
    ((const double *)
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__get_const_function__Fk_Request__joints(untyped_member, index));
  double * value =
    (double *)(untyped_value);
  *value = *item;
}

void tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__assign_function__Fk_Request__joints(
  void * untyped_member, size_t index, const void * untyped_value)
{
  double * item =
    ((double *)
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__get_function__Fk_Request__joints(untyped_member, index));
  const double * value =
    (const double *)(untyped_value);
  *item = *value;
}

bool tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__resize_function__Fk_Request__joints(
  void * untyped_member, size_t size)
{
  rosidl_runtime_c__double__Sequence * member =
    (rosidl_runtime_c__double__Sequence *)(untyped_member);
  rosidl_runtime_c__double__Sequence__fini(member);
  return rosidl_runtime_c__double__Sequence__init(member, size);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_member_array[2] = {
  {
    "frame",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__Fk_Request, frame),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "joints",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__Fk_Request, joints),  // bytes offset in struct
    NULL,  // default value
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__size_function__Fk_Request__joints,  // size() function pointer
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__get_const_function__Fk_Request__joints,  // get_const(index) function pointer
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__get_function__Fk_Request__joints,  // get(index) function pointer
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__fetch_function__Fk_Request__joints,  // fetch(index, &value) function pointer
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__assign_function__Fk_Request__joints,  // assign(index, value) function pointer
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__resize_function__Fk_Request__joints  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_members = {
  "tl_ros2_interface__srv",  // message namespace
  "Fk_Request",  // message name
  2,  // number of fields
  sizeof(tl_ros2_interface__srv__Fk_Request),
  tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_member_array,  // message members
  tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_type_support_handle = {
  0,
  &tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk_Request)() {
  if (!tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__srv__Fk_Request__rosidl_typesupport_introspection_c__Fk_Request_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif

// already included above
// #include <stddef.h>
// already included above
// #include "tl_ros2_interface/srv/detail/fk__rosidl_typesupport_introspection_c.h"
// already included above
// #include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
// already included above
// #include "rosidl_typesupport_introspection_c/field_types.h"
// already included above
// #include "rosidl_typesupport_introspection_c/identifier.h"
// already included above
// #include "rosidl_typesupport_introspection_c/message_introspection.h"
// already included above
// #include "tl_ros2_interface/srv/detail/fk__functions.h"
// already included above
// #include "tl_ros2_interface/srv/detail/fk__struct.h"


// Include directives for member types
// Member `message`
#include "rosidl_runtime_c/string_functions.h"
// Member `pose`
#include "tl_ros2_interface/msg/cartesian_pose.h"
// Member `pose`
#include "tl_ros2_interface/msg/detail/cartesian_pose__rosidl_typesupport_introspection_c.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__srv__Fk_Response__init(message_memory);
}

void tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_fini_function(void * message_memory)
{
  tl_ros2_interface__srv__Fk_Response__fini(message_memory);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_member_array[3] = {
  {
    "status",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__Fk_Response, status),  // bytes offset in struct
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
    offsetof(tl_ros2_interface__srv__Fk_Response, message),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "pose",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message (initialized later)
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__srv__Fk_Response, pose),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_members = {
  "tl_ros2_interface__srv",  // message namespace
  "Fk_Response",  // message name
  3,  // number of fields
  sizeof(tl_ros2_interface__srv__Fk_Response),
  tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_member_array,  // message members
  tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_type_support_handle = {
  0,
  &tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk_Response)() {
  tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_member_array[2].members_ =
    ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, CartesianPose)();
  if (!tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__srv__Fk_Response__rosidl_typesupport_introspection_c__Fk_Response_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif

#include "rosidl_runtime_c/service_type_support_struct.h"
// already included above
// #include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
// already included above
// #include "tl_ros2_interface/srv/detail/fk__rosidl_typesupport_introspection_c.h"
// already included above
// #include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/service_introspection.h"

// this is intentionally not const to allow initialization later to prevent an initialization race
static rosidl_typesupport_introspection_c__ServiceMembers tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_members = {
  "tl_ros2_interface__srv",  // service namespace
  "Fk",  // service name
  // these two fields are initialized below on the first access
  NULL,  // request message
  // tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_Request_message_type_support_handle,
  NULL  // response message
  // tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_Response_message_type_support_handle
};

static rosidl_service_type_support_t tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_type_support_handle = {
  0,
  &tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_members,
  get_service_typesupport_handle_function,
};

// Forward declaration of request/response type support functions
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk_Request)();

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk_Response)();

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_service_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk)() {
  if (!tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  rosidl_typesupport_introspection_c__ServiceMembers * service_members =
    (rosidl_typesupport_introspection_c__ServiceMembers *)tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_type_support_handle.data;

  if (!service_members->request_members_) {
    service_members->request_members_ =
      (const rosidl_typesupport_introspection_c__MessageMembers *)
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk_Request)()->data;
  }
  if (!service_members->response_members_) {
    service_members->response_members_ =
      (const rosidl_typesupport_introspection_c__MessageMembers *)
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, srv, Fk_Response)()->data;
  }

  return &tl_ros2_interface__srv__detail__fk__rosidl_typesupport_introspection_c__Fk_service_type_support_handle;
}
