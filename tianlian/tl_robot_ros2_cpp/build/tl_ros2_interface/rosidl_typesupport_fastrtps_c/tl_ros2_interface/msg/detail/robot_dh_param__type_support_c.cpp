// generated from rosidl_typesupport_fastrtps_c/resource/idl__type_support_c.cpp.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/robot_dh_param__rosidl_typesupport_fastrtps_c.h"


#include <cassert>
#include <limits>
#include <string>
#include "rosidl_typesupport_fastrtps_c/identifier.h"
#include "rosidl_typesupport_fastrtps_c/wstring_conversion.hpp"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_fastrtps_c__visibility_control.h"
#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.h"
#include "tl_ros2_interface/msg/detail/robot_dh_param__functions.h"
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

#include "rosidl_runtime_c/primitives_sequence.h"  // a, alpha, d, theta
#include "rosidl_runtime_c/primitives_sequence_functions.h"  // a, alpha, d, theta

// forward declare type support functions


using _RobotDHParam__ros_msg_type = tl_ros2_interface__msg__RobotDHParam;

static bool _RobotDHParam__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  const _RobotDHParam__ros_msg_type * ros_message = static_cast<const _RobotDHParam__ros_msg_type *>(untyped_ros_message);
  // Field name: alpha
  {
    size_t size = ros_message->alpha.size;
    auto array_ptr = ros_message->alpha.data;
    cdr << static_cast<uint32_t>(size);
    cdr.serializeArray(array_ptr, size);
  }

  // Field name: a
  {
    size_t size = ros_message->a.size;
    auto array_ptr = ros_message->a.data;
    cdr << static_cast<uint32_t>(size);
    cdr.serializeArray(array_ptr, size);
  }

  // Field name: theta
  {
    size_t size = ros_message->theta.size;
    auto array_ptr = ros_message->theta.data;
    cdr << static_cast<uint32_t>(size);
    cdr.serializeArray(array_ptr, size);
  }

  // Field name: d
  {
    size_t size = ros_message->d.size;
    auto array_ptr = ros_message->d.data;
    cdr << static_cast<uint32_t>(size);
    cdr.serializeArray(array_ptr, size);
  }

  // Field name: euler_angle
  {
    cdr << ros_message->euler_angle;
  }

  // Field name: mounting_angle
  {
    cdr << ros_message->mounting_angle;
  }

  return true;
}

static bool _RobotDHParam__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  _RobotDHParam__ros_msg_type * ros_message = static_cast<_RobotDHParam__ros_msg_type *>(untyped_ros_message);
  // Field name: alpha
  {
    uint32_t cdrSize;
    cdr >> cdrSize;
    size_t size = static_cast<size_t>(cdrSize);

    // Check there are at least 'size' remaining bytes in the CDR stream before resizing
    auto old_state = cdr.getState();
    bool correct_size = cdr.jump(size);
    cdr.setState(old_state);
    if (!correct_size) {
      fprintf(stderr, "sequence size exceeds remaining buffer\n");
      return false;
    }

    if (ros_message->alpha.data) {
      rosidl_runtime_c__double__Sequence__fini(&ros_message->alpha);
    }
    if (!rosidl_runtime_c__double__Sequence__init(&ros_message->alpha, size)) {
      fprintf(stderr, "failed to create array for field 'alpha'");
      return false;
    }
    auto array_ptr = ros_message->alpha.data;
    cdr.deserializeArray(array_ptr, size);
  }

  // Field name: a
  {
    uint32_t cdrSize;
    cdr >> cdrSize;
    size_t size = static_cast<size_t>(cdrSize);

    // Check there are at least 'size' remaining bytes in the CDR stream before resizing
    auto old_state = cdr.getState();
    bool correct_size = cdr.jump(size);
    cdr.setState(old_state);
    if (!correct_size) {
      fprintf(stderr, "sequence size exceeds remaining buffer\n");
      return false;
    }

    if (ros_message->a.data) {
      rosidl_runtime_c__double__Sequence__fini(&ros_message->a);
    }
    if (!rosidl_runtime_c__double__Sequence__init(&ros_message->a, size)) {
      fprintf(stderr, "failed to create array for field 'a'");
      return false;
    }
    auto array_ptr = ros_message->a.data;
    cdr.deserializeArray(array_ptr, size);
  }

  // Field name: theta
  {
    uint32_t cdrSize;
    cdr >> cdrSize;
    size_t size = static_cast<size_t>(cdrSize);

    // Check there are at least 'size' remaining bytes in the CDR stream before resizing
    auto old_state = cdr.getState();
    bool correct_size = cdr.jump(size);
    cdr.setState(old_state);
    if (!correct_size) {
      fprintf(stderr, "sequence size exceeds remaining buffer\n");
      return false;
    }

    if (ros_message->theta.data) {
      rosidl_runtime_c__double__Sequence__fini(&ros_message->theta);
    }
    if (!rosidl_runtime_c__double__Sequence__init(&ros_message->theta, size)) {
      fprintf(stderr, "failed to create array for field 'theta'");
      return false;
    }
    auto array_ptr = ros_message->theta.data;
    cdr.deserializeArray(array_ptr, size);
  }

  // Field name: d
  {
    uint32_t cdrSize;
    cdr >> cdrSize;
    size_t size = static_cast<size_t>(cdrSize);

    // Check there are at least 'size' remaining bytes in the CDR stream before resizing
    auto old_state = cdr.getState();
    bool correct_size = cdr.jump(size);
    cdr.setState(old_state);
    if (!correct_size) {
      fprintf(stderr, "sequence size exceeds remaining buffer\n");
      return false;
    }

    if (ros_message->d.data) {
      rosidl_runtime_c__double__Sequence__fini(&ros_message->d);
    }
    if (!rosidl_runtime_c__double__Sequence__init(&ros_message->d, size)) {
      fprintf(stderr, "failed to create array for field 'd'");
      return false;
    }
    auto array_ptr = ros_message->d.data;
    cdr.deserializeArray(array_ptr, size);
  }

  // Field name: euler_angle
  {
    cdr >> ros_message->euler_angle;
  }

  // Field name: mounting_angle
  {
    cdr >> ros_message->mounting_angle;
  }

  return true;
}  // NOLINT(readability/fn_size)

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t get_serialized_size_tl_ros2_interface__msg__RobotDHParam(
  const void * untyped_ros_message,
  size_t current_alignment)
{
  const _RobotDHParam__ros_msg_type * ros_message = static_cast<const _RobotDHParam__ros_msg_type *>(untyped_ros_message);
  (void)ros_message;
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // field.name alpha
  {
    size_t array_size = ros_message->alpha.size;
    auto array_ptr = ros_message->alpha.data;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);
    (void)array_ptr;
    size_t item_size = sizeof(array_ptr[0]);
    current_alignment += array_size * item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name a
  {
    size_t array_size = ros_message->a.size;
    auto array_ptr = ros_message->a.data;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);
    (void)array_ptr;
    size_t item_size = sizeof(array_ptr[0]);
    current_alignment += array_size * item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name theta
  {
    size_t array_size = ros_message->theta.size;
    auto array_ptr = ros_message->theta.data;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);
    (void)array_ptr;
    size_t item_size = sizeof(array_ptr[0]);
    current_alignment += array_size * item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name d
  {
    size_t array_size = ros_message->d.size;
    auto array_ptr = ros_message->d.data;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);
    (void)array_ptr;
    size_t item_size = sizeof(array_ptr[0]);
    current_alignment += array_size * item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name euler_angle
  {
    size_t item_size = sizeof(ros_message->euler_angle);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name mounting_angle
  {
    size_t item_size = sizeof(ros_message->mounting_angle);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }

  return current_alignment - initial_alignment;
}

static uint32_t _RobotDHParam__get_serialized_size(const void * untyped_ros_message)
{
  return static_cast<uint32_t>(
    get_serialized_size_tl_ros2_interface__msg__RobotDHParam(
      untyped_ros_message, 0));
}

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t max_serialized_size_tl_ros2_interface__msg__RobotDHParam(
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

  // member: alpha
  {
    size_t array_size = 0;
    full_bounded = false;
    is_plain = false;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: a
  {
    size_t array_size = 0;
    full_bounded = false;
    is_plain = false;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: theta
  {
    size_t array_size = 0;
    full_bounded = false;
    is_plain = false;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: d
  {
    size_t array_size = 0;
    full_bounded = false;
    is_plain = false;
    current_alignment += padding +
      eprosima::fastcdr::Cdr::alignment(current_alignment, padding);

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: euler_angle
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: mounting_angle
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }

  size_t ret_val = current_alignment - initial_alignment;
  if (is_plain) {
    // All members are plain, and type is not empty.
    // We still need to check that the in-memory alignment
    // is the same as the CDR mandated alignment.
    using DataType = tl_ros2_interface__msg__RobotDHParam;
    is_plain =
      (
      offsetof(DataType, mounting_angle) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static size_t _RobotDHParam__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_tl_ros2_interface__msg__RobotDHParam(
    full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}


static message_type_support_callbacks_t __callbacks_RobotDHParam = {
  "tl_ros2_interface::msg",
  "RobotDHParam",
  _RobotDHParam__cdr_serialize,
  _RobotDHParam__cdr_deserialize,
  _RobotDHParam__get_serialized_size,
  _RobotDHParam__max_serialized_size
};

static rosidl_message_type_support_t _RobotDHParam__type_support = {
  rosidl_typesupport_fastrtps_c__identifier,
  &__callbacks_RobotDHParam,
  get_message_typesupport_handle_function,
};

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, RobotDHParam)() {
  return &_RobotDHParam__type_support;
}

#if defined(__cplusplus)
}
#endif
