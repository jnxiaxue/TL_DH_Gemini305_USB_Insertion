// generated from rosidl_typesupport_fastrtps_c/resource/idl__type_support_c.cpp.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/robot_joint_param__rosidl_typesupport_fastrtps_c.h"


#include <cassert>
#include <limits>
#include <string>
#include "rosidl_typesupport_fastrtps_c/identifier.h"
#include "rosidl_typesupport_fastrtps_c/wstring_conversion.hpp"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support.h"
#include "tl_ros2_interface/msg/rosidl_typesupport_fastrtps_c__visibility_control.h"
#include "tl_ros2_interface/msg/detail/robot_joint_param__struct.h"
#include "tl_ros2_interface/msg/detail/robot_joint_param__functions.h"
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


// forward declare type support functions


using _RobotJointParam__ros_msg_type = tl_ros2_interface__msg__RobotJointParam;

static bool _RobotJointParam__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  const _RobotJointParam__ros_msg_type * ros_message = static_cast<const _RobotJointParam__ros_msg_type *>(untyped_ros_message);
  // Field name: reduction_ratio
  {
    cdr << ros_message->reduction_ratio;
  }

  // Field name: encoder_resolution
  {
    cdr << ros_message->encoder_resolution;
  }

  // Field name: pos_sw_limit
  {
    cdr << ros_message->pos_sw_limit;
  }

  // Field name: neg_sw_limit
  {
    cdr << ros_message->neg_sw_limit;
  }

  // Field name: rated_rot_speed
  {
    cdr << ros_message->rated_rot_speed;
  }

  // Field name: rated_derot_speed
  {
    cdr << ros_message->rated_derot_speed;
  }

  // Field name: max_rot_speed
  {
    cdr << ros_message->max_rot_speed;
  }

  // Field name: max_derot_speed
  {
    cdr << ros_message->max_derot_speed;
  }

  // Field name: rated_vel
  {
    cdr << ros_message->rated_vel;
  }

  // Field name: rated_devel
  {
    cdr << ros_message->rated_devel;
  }

  // Field name: max_acc
  {
    cdr << ros_message->max_acc;
  }

  // Field name: max_dec
  {
    cdr << ros_message->max_dec;
  }

  // Field name: direction
  {
    cdr << ros_message->direction;
  }

  return true;
}

static bool _RobotJointParam__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  if (!untyped_ros_message) {
    fprintf(stderr, "ros message handle is null\n");
    return false;
  }
  _RobotJointParam__ros_msg_type * ros_message = static_cast<_RobotJointParam__ros_msg_type *>(untyped_ros_message);
  // Field name: reduction_ratio
  {
    cdr >> ros_message->reduction_ratio;
  }

  // Field name: encoder_resolution
  {
    cdr >> ros_message->encoder_resolution;
  }

  // Field name: pos_sw_limit
  {
    cdr >> ros_message->pos_sw_limit;
  }

  // Field name: neg_sw_limit
  {
    cdr >> ros_message->neg_sw_limit;
  }

  // Field name: rated_rot_speed
  {
    cdr >> ros_message->rated_rot_speed;
  }

  // Field name: rated_derot_speed
  {
    cdr >> ros_message->rated_derot_speed;
  }

  // Field name: max_rot_speed
  {
    cdr >> ros_message->max_rot_speed;
  }

  // Field name: max_derot_speed
  {
    cdr >> ros_message->max_derot_speed;
  }

  // Field name: rated_vel
  {
    cdr >> ros_message->rated_vel;
  }

  // Field name: rated_devel
  {
    cdr >> ros_message->rated_devel;
  }

  // Field name: max_acc
  {
    cdr >> ros_message->max_acc;
  }

  // Field name: max_dec
  {
    cdr >> ros_message->max_dec;
  }

  // Field name: direction
  {
    cdr >> ros_message->direction;
  }

  return true;
}  // NOLINT(readability/fn_size)

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t get_serialized_size_tl_ros2_interface__msg__RobotJointParam(
  const void * untyped_ros_message,
  size_t current_alignment)
{
  const _RobotJointParam__ros_msg_type * ros_message = static_cast<const _RobotJointParam__ros_msg_type *>(untyped_ros_message);
  (void)ros_message;
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // field.name reduction_ratio
  {
    size_t item_size = sizeof(ros_message->reduction_ratio);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name encoder_resolution
  {
    size_t item_size = sizeof(ros_message->encoder_resolution);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name pos_sw_limit
  {
    size_t item_size = sizeof(ros_message->pos_sw_limit);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name neg_sw_limit
  {
    size_t item_size = sizeof(ros_message->neg_sw_limit);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name rated_rot_speed
  {
    size_t item_size = sizeof(ros_message->rated_rot_speed);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name rated_derot_speed
  {
    size_t item_size = sizeof(ros_message->rated_derot_speed);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name max_rot_speed
  {
    size_t item_size = sizeof(ros_message->max_rot_speed);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name max_derot_speed
  {
    size_t item_size = sizeof(ros_message->max_derot_speed);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name rated_vel
  {
    size_t item_size = sizeof(ros_message->rated_vel);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name rated_devel
  {
    size_t item_size = sizeof(ros_message->rated_devel);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name max_acc
  {
    size_t item_size = sizeof(ros_message->max_acc);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name max_dec
  {
    size_t item_size = sizeof(ros_message->max_dec);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // field.name direction
  {
    size_t item_size = sizeof(ros_message->direction);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }

  return current_alignment - initial_alignment;
}

static uint32_t _RobotJointParam__get_serialized_size(const void * untyped_ros_message)
{
  return static_cast<uint32_t>(
    get_serialized_size_tl_ros2_interface__msg__RobotJointParam(
      untyped_ros_message, 0));
}

ROSIDL_TYPESUPPORT_FASTRTPS_C_PUBLIC_tl_ros2_interface
size_t max_serialized_size_tl_ros2_interface__msg__RobotJointParam(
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

  // member: reduction_ratio
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: encoder_resolution
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }
  // member: pos_sw_limit
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: neg_sw_limit
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: rated_rot_speed
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: rated_derot_speed
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: max_rot_speed
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: max_derot_speed
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: rated_vel
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: rated_devel
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: max_acc
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: max_dec
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }
  // member: direction
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }

  size_t ret_val = current_alignment - initial_alignment;
  if (is_plain) {
    // All members are plain, and type is not empty.
    // We still need to check that the in-memory alignment
    // is the same as the CDR mandated alignment.
    using DataType = tl_ros2_interface__msg__RobotJointParam;
    is_plain =
      (
      offsetof(DataType, direction) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static size_t _RobotJointParam__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_tl_ros2_interface__msg__RobotJointParam(
    full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}


static message_type_support_callbacks_t __callbacks_RobotJointParam = {
  "tl_ros2_interface::msg",
  "RobotJointParam",
  _RobotJointParam__cdr_serialize,
  _RobotJointParam__cdr_deserialize,
  _RobotJointParam__get_serialized_size,
  _RobotJointParam__max_serialized_size
};

static rosidl_message_type_support_t _RobotJointParam__type_support = {
  rosidl_typesupport_fastrtps_c__identifier,
  &__callbacks_RobotJointParam,
  get_message_typesupport_handle_function,
};

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_c, tl_ros2_interface, msg, RobotJointParam)() {
  return &_RobotJointParam__type_support;
}

#if defined(__cplusplus)
}
#endif
