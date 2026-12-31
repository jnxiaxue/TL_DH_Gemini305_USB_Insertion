// generated from rosidl_typesupport_fastrtps_c/resource/idl__type_support_c.cpp.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/modbus_master_param__rosidl_typesupport_fastrtps_c.h"


#include <cassert>
#include <limits>
#include <string>
#include "rosidl_typesupport_fastrtps_c/identifier.h"
#include "rosidl_typesupport_fastrtps_c/wstring_conversion.hpp"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_fastrtps_c__visibility_control.h"
#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.h"
#include "tl_ros2_interface/msg/detail/modbus_master_param__functions.h"
#include "fastcdr/Cdr.h"

#ifndef _WIN32
# pragma GCC diagnostic push
# pragma GCC diagnostic ignored "-Wunused-parameter"
# ifdef __clang__
#  pragma clang diagnostic ignored "-Wdeprecated-register"
#  pragma clang diagnostic ignored "-Wreturn-type-c-linkage"
# endif
#endif
#ifndef _WIN32
# pragma GCC diagnostic pop
#endif

// includes and forward declarations of message dependencies and their conversion functions

#if defined(__cplusplus)
extern "C"
{
#endif

#include "rosidl_runtime_c/string.h"  // type
#include "rosidl_runtime_c/string_functions.h"  // type
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__functions.h"  // rtu
#include "tl_ros2_interface/msg/detail/modbus_tcp_param__functions.h"  // tcp

// forward declare type support functions
size_t get_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
  const void * untyped_ros_message,
  size_t current_alignment);

size_t max_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment);

const rosidl_message_type_support_t *
  ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusRTUParam)();
size_t get_serialized_size_tl_ros2_interface__msg__ModbusTCPParam(
  const void * untyped_ros_message,
  size_t current_alignment);

size_t max_serialized_size_tl_ros2_interface__msg__ModbusTCPParam(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment);

const rosidl_message_type_support_t *
  ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusTCPParam)();


using _ModbusMasterParam__ros_msg_type = tl_ros2_interface__msg__ModbusMasterParam;

static bool _ModbusMasterParam__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  const _ModbusMasterParam__ros_msg_type * ros_message = static_cast<const _ModbusMasterParam__ros_msg_type *>(untyped_ros_message);
  // Field name: type
  {
    const rosidl_runtime_c__String * str = &ros_message->type;
    if (str->capacity == 0 || str->capacity <= str->size) {
      fprintf(stderr, "string capacity not greater than size\n");
      return false;
    }
    if (str->data[str->size] != '\0') {
      fprintf(stderr, "string not null-terminated\n");
      return false;
    }
    cdr << str->data;
  }

  // Field name: start_addr
  {
    cdr << (ros_message->start_addr ? true : false);
  }

  // Field name: tcp
  {
    const message_type_support_callbacks_t * callbacks =
      static_cast<const message_type_support_callbacks_t *>(
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(
        rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusTCPParam
      )()->data);
    if (!callbacks->cdr_serialize(
        &ros_message->tcp, cdr))
    {
      return false;
    }
  }

  // Field name: rtu
  {
    const message_type_support_callbacks_t * callbacks =
      static_cast<const message_type_support_callbacks_t *>(
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(
        rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusRTUParam
      )()->data);
    if (!callbacks->cdr_serialize(
        &ros_message->rtu, cdr))
    {
      return false;
    }
  }

  return true;
}

static bool _ModbusMasterParam__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  _ModbusMasterParam__ros_msg_type * ros_message = static_cast<_ModbusMasterParam__ros_msg_type *>(untyped_ros_message);
  // Field name: type
  {
    std::string tmp;
    cdr >> tmp;
    if (!ros_message->type.data) {
      rosidl_runtime_c__String__init(&ros_message->type);
    }
    bool succeeded = rosidl_runtime_c__String__assign(
      &ros_message->type,
      tmp.c_str());
    if (!succeeded) {
      fprintf(stderr, "failed to assign string into field 'type'\n");
      return false;
    }
  }

  // Field name: start_addr
  {
    uint8_t tmp;
    cdr >> tmp;
    ros_message->start_addr = tmp ? true : false;
  }

  // Field name: tcp
  {
    const message_type_support_callbacks_t * callbacks =
      static_cast<const message_type_support_callbacks_t *>(
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(
        rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusTCPParam
      )()->data);
    if (!callbacks->cdr_deserialize(
        cdr, &ros_message->tcp))
    {
      return false;
    }
  }

  // Field name: rtu
  {
    const message_type_support_callbacks_t * callbacks =
      static_cast<const message_type_support_callbacks_t *>(
      ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(
        rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusRTUParam
      )()->data);
    if (!callbacks->cdr_deserialize(
        cdr, &ros_message->rtu))
    {
      return false;
    }
  }

  return true;
}  // NOLINT(readability/fn_size)

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t get_serialized_size_tl_ros2_interface__msg__ModbusMasterParam(
  const void * untyped_ros_message,
  size_t current_alignment)
{
  const _ModbusMasterParam__ros_msg_type * ros_message = static_cast<const _ModbusMasterParam__ros_msg_type *>(untyped_ros_message);
  (void)ros_message;
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // field.name type
  current_alignment += padding +
    eprosima::fastcdr::Cdr::alignment(current_alignment, padding) +
    (ros_message->type.size + 1);
  // field.name start_addr
  {
    size_t item_size = sizeof(ros_message->start_addr);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name tcp

  current_alignment += get_serialized_size_tl_ros2_interface__msg__ModbusTCPParam(
    &(ros_message->tcp), current_alignment);
  // field.name rtu

  current_alignment += get_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
    &(ros_message->rtu), current_alignment);

  return current_alignment - initial_alignment;
}

static uint32_t _ModbusMasterParam__get_serialized_size(const void * untyped_ros_message)
{
  return static_cast<uint32_t>(
    get_serialized_size_tl_ros2_interface__msg__ModbusMasterParam(
      untyped_ros_message, 0));
}

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t max_serialized_size_tl_ros2_interface__msg__ModbusMasterParam(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment)
{
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  size_t last_member_size = 0;
  (void)last_member_size;
  (void)padding;
  (void)wchar_size;

  full_bounded = true;
  is_plain = true;

  // member: type
  {
    size_t array_size = 1;

    full_bounded = false;
    is_plain = false;
    for (size_t index = 0; index < array_size; ++index) {
      current_alignment += padding +
        eprosima::fastcdr::Cdr::alignment(current_alignment, padding) +
        1;
    }
  }
  // member: start_addr
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint8_t);
    current_alignment += array_size * sizeof(uint8_t);
  }
  // member: tcp
  {
    size_t array_size = 1;


    last_member_size = 0;
    for (size_t index = 0; index < array_size; ++index) {
      bool inner_full_bounded;
      bool inner_is_plain;
      size_t inner_size;
      inner_size =
        max_serialized_size_tl_ros2_interface__msg__ModbusTCPParam(
        inner_full_bounded, inner_is_plain, current_alignment);
      last_member_size += inner_size;
      current_alignment += inner_size;
      full_bounded &= inner_full_bounded;
      is_plain &= inner_is_plain;
    }
  }
  // member: rtu
  {
    size_t array_size = 1;


    last_member_size = 0;
    for (size_t index = 0; index < array_size; ++index) {
      bool inner_full_bounded;
      bool inner_is_plain;
      size_t inner_size;
      inner_size =
        max_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
        inner_full_bounded, inner_is_plain, current_alignment);
      last_member_size += inner_size;
      current_alignment += inner_size;
      full_bounded &= inner_full_bounded;
      is_plain &= inner_is_plain;
    }
  }

  size_t ret_val = current_alignment - initial_alignment;
  if (is_plain) {
    // All members are plain, and type is not empty.
    // We still need to check that the in-memory alignment
    // is the same as the CDR mandated alignment.
    using DataType = tl_ros2_interface__msg__ModbusMasterParam;
    is_plain =
      (
      offsetof(DataType, rtu) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static size_t _ModbusMasterParam__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_tl_ros2_interface__msg__ModbusMasterParam(
    full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}


static message_type_support_callbacks_t __callbacks_ModbusMasterParam = {
  "tl_ros2_interface::msg",
  "ModbusMasterParam",
  _ModbusMasterParam__cdr_serialize,
  _ModbusMasterParam__cdr_deserialize,
  _ModbusMasterParam__get_serialized_size,
  _ModbusMasterParam__max_serialized_size
};

static rosidl_message_type_support_t _ModbusMasterParam__type_support = {
  rosidl_typesupport_fastrtps_c__identifier,
  &__callbacks_ModbusMasterParam,
  get_message_typesupport_handle_function,
};

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusMasterParam)() {
  return &_ModbusMasterParam__type_support;
}

#if defined(__cplusplus)
}
#endif
