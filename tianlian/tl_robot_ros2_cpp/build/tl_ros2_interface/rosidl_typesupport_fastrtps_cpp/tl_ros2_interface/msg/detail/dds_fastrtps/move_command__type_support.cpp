// generated from rosidl_typesupport_fastrtps_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/move_command__rosidl_typesupport_fastrtps_cpp.hpp"
#include "tl_ros2_interface/msg/detail/move_command__struct.hpp"

#include <limits>
#include <stdexcept>
#include <string>
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_fastrtps_cpp/identifier.hpp"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support.h"
#include "rosidl_typesupport_fastrtps_cpp/message_type_support_decl.hpp"
#include "rosidl_typesupport_fastrtps_cpp/wstring_conversion.hpp"
#include "fastcdr/Cdr.h"


// forward declaration of message dependencies and their conversion functions

namespace tl_ros2_interface
{

namespace msg
{

namespace typesupport_fastrtps_cpp
{

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
cdr_serialize(
  const tl_ros2_interface::msg::MoveCommand & ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  // Member: target_pos_value
  {
    cdr << ros_message.target_pos_value;
  }
  // Member: coord
  cdr << ros_message.coord;
  // Member: velocity
  cdr << ros_message.velocity;
  // Member: velocity_sync
  cdr << ros_message.velocity_sync;
  // Member: acc
  cdr << ros_message.acc;
  // Member: dec
  cdr << ros_message.dec;
  // Member: pl
  cdr << ros_message.pl;
  // Member: tool_num
  cdr << ros_message.tool_num;
  // Member: user_num
  cdr << ros_message.user_num;
  // Member: para_sync
  cdr << (ros_message.para_sync ? true : false);
  return true;
}

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  tl_ros2_interface::msg::MoveCommand & ros_message)
{
  // Member: target_pos_value
  {
    cdr >> ros_message.target_pos_value;
  }

  // Member: coord
  cdr >> ros_message.coord;

  // Member: velocity
  cdr >> ros_message.velocity;

  // Member: velocity_sync
  cdr >> ros_message.velocity_sync;

  // Member: acc
  cdr >> ros_message.acc;

  // Member: dec
  cdr >> ros_message.dec;

  // Member: pl
  cdr >> ros_message.pl;

  // Member: tool_num
  cdr >> ros_message.tool_num;

  // Member: user_num
  cdr >> ros_message.user_num;

  // Member: para_sync
  {
    uint8_t tmp;
    cdr >> tmp;
    ros_message.para_sync = tmp ? true : false;
  }

  return true;
}  // NOLINT(readability/fn_size)

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
get_serialized_size(
  const tl_ros2_interface::msg::MoveCommand & ros_message,
  size_t current_alignment)
{
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // Member: target_pos_value
  {
    size_t array_size = 14;
    size_t item_size = sizeof(ros_message.target_pos_value[0]);
    current_alignment += array_size * item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: coord
  {
    size_t item_size = sizeof(ros_message.coord);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: velocity
  {
    size_t item_size = sizeof(ros_message.velocity);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: velocity_sync
  {
    size_t item_size = sizeof(ros_message.velocity_sync);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: acc
  {
    size_t item_size = sizeof(ros_message.acc);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: dec
  {
    size_t item_size = sizeof(ros_message.dec);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: pl
  {
    size_t item_size = sizeof(ros_message.pl);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: tool_num
  {
    size_t item_size = sizeof(ros_message.tool_num);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: user_num
  {
    size_t item_size = sizeof(ros_message.user_num);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: para_sync
  {
    size_t item_size = sizeof(ros_message.para_sync);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }

  return current_alignment - initial_alignment;
}

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
max_serialized_size_MoveCommand(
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


  // Member: target_pos_value
  {
    size_t array_size = 14;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }

  // Member: coord
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }

  // Member: velocity
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }

  // Member: velocity_sync
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }

  // Member: acc
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }

  // Member: dec
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint64_t);
    current_alignment += array_size * sizeof(uint64_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint64_t));
  }

  // Member: pl
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }

  // Member: tool_num
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }

  // Member: user_num
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint32_t);
    current_alignment += array_size * sizeof(uint32_t) +
      eprosima::fastcdr::Cdr::alignment(current_alignment, sizeof(uint32_t));
  }

  // Member: para_sync
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint8_t);
    current_alignment += array_size * sizeof(uint8_t);
  }

  size_t ret_val = current_alignment - initial_alignment;
  if (is_plain) {
    // All members are plain, and type is not empty.
    // We still need to check that the in-memory alignment
    // is the same as the CDR mandated alignment.
    using DataType = tl_ros2_interface::msg::MoveCommand;
    is_plain =
      (
      offsetof(DataType, para_sync) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static bool _MoveCommand__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  auto typed_message =
    static_cast<const tl_ros2_interface::msg::MoveCommand *>(
    untyped_ros_message);
  return cdr_serialize(*typed_message, cdr);
}

static bool _MoveCommand__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  auto typed_message =
    static_cast<tl_ros2_interface::msg::MoveCommand *>(
    untyped_ros_message);
  return cdr_deserialize(cdr, *typed_message);
}

static uint32_t _MoveCommand__get_serialized_size(
  const void * untyped_ros_message)
{
  auto typed_message =
    static_cast<const tl_ros2_interface::msg::MoveCommand *>(
    untyped_ros_message);
  return static_cast<uint32_t>(get_serialized_size(*typed_message, 0));
}

static size_t _MoveCommand__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_MoveCommand(full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}

static message_type_support_callbacks_t _MoveCommand__callbacks = {
  "tl_ros2_interface::msg",
  "MoveCommand",
  _MoveCommand__cdr_serialize,
  _MoveCommand__cdr_deserialize,
  _MoveCommand__get_serialized_size,
  _MoveCommand__max_serialized_size
};

static rosidl_message_type_support_t _MoveCommand__handle = {
  rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
  &_MoveCommand__callbacks,
  get_message_typesupport_handle_function,
};

}  // namespace typesupport_fastrtps_cpp

}  // namespace msg

}  // namespace tl_ros2_interface

namespace rosidl_typesupport_fastrtps_cpp
{

template<>
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_EXPORT_tl_ros2_interface
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::msg::MoveCommand>()
{
  return &tl_ros2_interface::msg::typesupport_fastrtps_cpp::_MoveCommand__handle;
}

}  // namespace rosidl_typesupport_fastrtps_cpp

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, tl_ros2_interface, msg, MoveCommand)() {
  return &tl_ros2_interface::msg::typesupport_fastrtps_cpp::_MoveCommand__handle;
}

#ifdef __cplusplus
}
#endif
