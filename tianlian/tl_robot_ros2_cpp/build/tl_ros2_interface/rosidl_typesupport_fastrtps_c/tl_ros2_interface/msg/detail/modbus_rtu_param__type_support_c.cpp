// generated from rosidl_typesupport_fastrtps_c/resource/idl__type_support_c.cpp.em
// with input from tl_ros2_interface:msg/ModbusRTUParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__rosidl_typesupport_fastrtps_c.h"


#include <cassert>
#include <limits>
#include <string>
#include "rosidl_typesupport_fastrtps_c/identifier.h"
#include "rosidl_typesupport_fastrtps_c/wstring_conversion.hpp"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_fastrtps_c__visibility_control.h"
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__struct.h"
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__functions.h"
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

#include "rosidl_runtime_c/string.h"  // check_bit
#include "rosidl_runtime_c/string_functions.h"  // check_bit

// forward declare type support functions


using _ModbusRTUParam__ros_msg_type = tl_ros2_interface__msg__ModbusRTUParam;

static bool _ModbusRTUParam__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  const _ModbusRTUParam__ros_msg_type * ros_message = static_cast<const _ModbusRTUParam__ros_msg_type *>(untyped_ros_message);
  // Field name: slave_id
  {
    cdr << ros_message->slave_id;
  }

  // Field name: port
  {
    cdr << ros_message->port;
  }

  // Field name: baudrate
  {
    cdr << ros_message->baudrate;
  }

  // Field name: data_bit
  {
    cdr << ros_message->data_bit;
  }

  // Field name: stop_bit
  {
    cdr << ros_message->stop_bit;
  }

  // Field name: check_bit
  {
    const rosidl_runtime_c__String * str = &ros_message->check_bit;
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

  return true;
}

static bool _ModbusRTUParam__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  _ModbusRTUParam__ros_msg_type * ros_message = static_cast<_ModbusRTUParam__ros_msg_type *>(untyped_ros_message);
  // Field name: slave_id
  {
    cdr >> ros_message->slave_id;
  }

  // Field name: port
  {
    cdr >> ros_message->port;
  }

  // Field name: baudrate
  {
    cdr >> ros_message->baudrate;
  }

  // Field name: data_bit
  {
    cdr >> ros_message->data_bit;
  }

  // Field name: stop_bit
  {
    cdr >> ros_message->stop_bit;
  }

  // Field name: check_bit
  {
    std::string tmp;
    cdr >> tmp;
    if (!ros_message->check_bit.data) {
      rosidl_runtime_c__String__init(&ros_message->check_bit);
    }
    bool succeeded = rosidl_runtime_c__String__assign(
      &ros_message->check_bit,
      tmp.c_str());
    if (!succeeded) {
      fprintf(stderr, "failed to assign string into field 'check_bit'\n");
      return false;
    }
  }

  return true;
}  // NOLINT(readability/fn_size)

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t get_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
  const void * untyped_ros_message,
  size_t current_alignment)
{
  const _ModbusRTUParam__ros_msg_type * ros_message = static_cast<const _ModbusRTUParam__ros_msg_type *>(untyped_ros_message);
  (void)ros_message;
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // field.name slave_id
  {
    size_t item_size = sizeof(ros_message->slave_id);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name port
  {
    size_t item_size = sizeof(ros_message->port);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name baudrate
  {
    size_t item_size = sizeof(ros_message->baudrate);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name data_bit
  {
    size_t item_size = sizeof(ros_message->data_bit);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name stop_bit
  {
    size_t item_size = sizeof(ros_message->stop_bit);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name check_bit
  current_alignment += padding +
    eprosima::fastcdr::Cdr::alignment(current_alignment, padding) +
    (ros_message->check_bit.size + 1);

  return current_alignment - initial_alignment;
}

static uint32_t _ModbusRTUParam__get_serialized_size(const void * untyped_ros_message)
{
  return static_cast<uint32_t>(
    get_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
      untyped_ros_message, 0));
}

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t max_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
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

  // member: slave_id
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: port
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: baudrate
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: data_bit
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: stop_bit
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: check_bit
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

  size_t ret_val = current_alignment - initial_alignment;
  if (is_plain) {
    // All members are plain, and type is not empty.
    // We still need to check that the in-memory alignment
    // is the same as the CDR mandated alignment.
    using DataType = tl_ros2_interface__msg__ModbusRTUParam;
    is_plain =
      (
      offsetof(DataType, check_bit) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static size_t _ModbusRTUParam__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_tl_ros2_interface__msg__ModbusRTUParam(
    full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}


static message_type_support_callbacks_t __callbacks_ModbusRTUParam = {
  "tl_ros2_interface::msg",
  "ModbusRTUParam",
  _ModbusRTUParam__cdr_serialize,
  _ModbusRTUParam__cdr_deserialize,
  _ModbusRTUParam__get_serialized_size,
  _ModbusRTUParam__max_serialized_size
};

static rosidl_message_type_support_t _ModbusRTUParam__type_support = {
  rosidl_typesupport_fastrtps_c__identifier,
  &__callbacks_ModbusRTUParam,
  get_message_typesupport_handle_function,
};

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, ModbusRTUParam)() {
  return &_ModbusRTUParam__type_support;
}

#if defined(__cplusplus)
}
#endif
