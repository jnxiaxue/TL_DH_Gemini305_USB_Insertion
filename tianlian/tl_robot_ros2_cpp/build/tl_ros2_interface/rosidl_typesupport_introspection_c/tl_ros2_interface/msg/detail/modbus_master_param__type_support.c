// generated from rosidl_typesupport_introspection_c/resource/idl__type_support.c.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice

#include <stddef.h>
#include "tl_ros2_interface/msg/detail/modbus_master_param__rosidl_typesupport_introspection_c.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_introspection_c__visibility_control.h"
#include "rosidl_typesupport_introspection_c/field_types.h"
#include "rosidl_typesupport_introspection_c/identifier.h"
#include "rosidl_typesupport_introspection_c/message_introspection.h"
#include "tl_ros2_interface/msg/detail/modbus_master_param__functions.h"
#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.h"


// Include directives for member types
// Member `type`
#include "rosidl_runtime_c/string_functions.h"
// Member `tcp`
#include "tl_ros2_interface/msg/modbus_tcp_param.h"
// Member `tcp`
#include "tl_ros2_interface/msg/detail/modbus_tcp_param__rosidl_typesupport_introspection_c.h"
// Member `rtu`
#include "tl_ros2_interface/msg/modbus_rtu_param.h"
// Member `rtu`
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__rosidl_typesupport_introspection_c.h"

#ifdef __cplusplus
extern "C"
{
#endif

void tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_init_function(
  void * message_memory, enum rosidl_runtime_c__message_initialization _init)
{
  // TODO(karsten1987): initializers are not yet implemented for typesupport c
  // see https://github.com/ros2/ros2/issues/397
  (void) _init;
  tl_ros2_interface__msg__ModbusMasterParam__init(message_memory);
}

void tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_fini_function(void * message_memory)
{
  tl_ros2_interface__msg__ModbusMasterParam__fini(message_memory);
}

static rosidl_typesupport_introspection_c__MessageMember tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_member_array[4] = {
  {
    "type",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_STRING,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ModbusMasterParam, type),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "start_addr",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_BOOLEAN,  // type
    0,  // upper bound of string
    NULL,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ModbusMasterParam, start_addr),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "tcp",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message (initialized later)
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ModbusMasterParam, tcp),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  },
  {
    "rtu",  // name
    rosidl_typesupport_introspection_c__ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    NULL,  // members of sub message (initialized later)
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface__msg__ModbusMasterParam, rtu),  // bytes offset in struct
    NULL,  // default value
    NULL,  // size() function pointer
    NULL,  // get_const(index) function pointer
    NULL,  // get(index) function pointer
    NULL,  // fetch(index, &value) function pointer
    NULL,  // assign(index, value) function pointer
    NULL  // resize(index) function pointer
  }
};

static const rosidl_typesupport_introspection_c__MessageMembers tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_members = {
  "tl_ros2_interface__msg",  // message namespace
  "ModbusMasterParam",  // message name
  4,  // number of fields
  sizeof(tl_ros2_interface__msg__ModbusMasterParam),
  tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_member_array,  // message members
  tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_init_function,  // function to initialize message memory (memory has to be allocated)
  tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_fini_function  // function to terminate message instance (will not free memory)
};

// this is not const since it must be initialized on first access
// since C does not allow non-integral compile-time constants
static rosidl_message_type_support_t tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_type_support_handle = {
  0,
  &tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_members,
  get_message_typesupport_handle_function,
};

ROSIDL_TYPESUPPORT_INTROSPECTION_C_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, ModbusMasterParam)() {
  tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_member_array[2].members_ =
    ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, ModbusTCPParam)();
  tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_member_array[3].members_ =
    ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_c, tl_ros2_interface, msg, ModbusRTUParam)();
  if (!tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_type_support_handle.typesupport_identifier) {
    tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_type_support_handle.typesupport_identifier =
      rosidl_typesupport_introspection_c__identifier;
  }
  return &tl_ros2_interface__msg__ModbusMasterParam__rosidl_typesupport_introspection_c__ModbusMasterParam_message_type_support_handle;
}
#ifdef __cplusplus
}
#endif
