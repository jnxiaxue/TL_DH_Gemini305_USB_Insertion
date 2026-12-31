// generated from rosidl_typesupport_fastrtps_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/modbus_master_param__rosidl_typesupport_fastrtps_cpp.hpp"
#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.hpp"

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
bool cdr_serialize(
  const tl_ros2_interface::msg::ModbusTCPParam &,
  eprosima::fastcdr::Cdr &);
bool cdr_deserialize(
  eprosima::fastcdr::Cdr &,
  tl_ros2_interface::msg::ModbusTCPParam &);
size_t get_serialized_size(
  const tl_ros2_interface::msg::ModbusTCPParam &,
  size_t current_alignment);
size_t
max_serialized_size_ModbusTCPParam(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment);
}  // namespace typesupport_fastrtps_cpp
}  // namespace msg
}  // namespace tl_ros2_interface

namespace tl_ros2_interface
{
namespace msg
{
namespace typesupport_fastrtps_cpp
{
bool cdr_serialize(
  const tl_ros2_interface::msg::ModbusRTUParam &,
  eprosima::fastcdr::Cdr &);
bool cdr_deserialize(
  eprosima::fastcdr::Cdr &,
  tl_ros2_interface::msg::ModbusRTUParam &);
size_t get_serialized_size(
  const tl_ros2_interface::msg::ModbusRTUParam &,
  size_t current_alignment);
size_t
max_serialized_size_ModbusRTUParam(
  bool & full_bounded,
  bool & is_plain,
  size_t current_alignment);
}  // namespace typesupport_fastrtps_cpp
}  // namespace msg
}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace msg
{

namespace typesupport_fastrtps_cpp
{

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
cdr_serialize(
  const tl_ros2_interface::msg::ModbusMasterParam & ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  // Member: type
  cdr << ros_message.type;
  // Member: start_addr
  cdr << (ros_message.start_addr ? true : false);
  // Member: tcp
  tl_ros2_interface::msg::typesupport_fastrtps_cpp::cdr_serialize(
    ros_message.tcp,
    cdr);
  // Member: rtu
  tl_ros2_interface::msg::typesupport_fastrtps_cpp::cdr_serialize(
    ros_message.rtu,
    cdr);
  return true;
}

bool
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  tl_ros2_interface::msg::ModbusMasterParam & ros_message)
{
  // Member: type
  cdr >> ros_message.type;

  // Member: start_addr
  {
    uint8_t tmp;
    cdr >> tmp;
    ros_message.start_addr = tmp ? true : false;
  }

  // Member: tcp
  tl_ros2_interface::msg::typesupport_fastrtps_cpp::cdr_deserialize(
    cdr, ros_message.tcp);

  // Member: rtu
  tl_ros2_interface::msg::typesupport_fastrtps_cpp::cdr_deserialize(
    cdr, ros_message.rtu);

  return true;
}  // NOLINT(readability/fn_size)

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
get_serialized_size(
  const tl_ros2_interface::msg::ModbusMasterParam & ros_message,
  size_t current_alignment)
{
  size_t initial_alignment = current_alignment;

  const size_t padding = 4;
  const size_t wchar_size = 4;
  (void)padding;
  (void)wchar_size;

  // Member: type
  current_alignment += padding +
    eprosima::fastcdr::Cdr::alignment(current_alignment, padding) +
    (ros_message.type.size() + 1);
  // Member: start_addr
  {
    size_t item_size = sizeof(ros_message.start_addr);
    current_alignment += item_size +
      eprosima::fastcdr::Cdr::alignment(current_alignment, item_size);
  }
  // Member: tcp

  current_alignment +=
    tl_ros2_interface::msg::typesupport_fastrtps_cpp::get_serialized_size(
    ros_message.tcp, current_alignment);
  // Member: rtu

  current_alignment +=
    tl_ros2_interface::msg::typesupport_fastrtps_cpp::get_serialized_size(
    ros_message.rtu, current_alignment);

  return current_alignment - initial_alignment;
}

size_t
ROSIDL_TYPESUPPORT_FASTRTPS_CPP_PUBLIC_tl_ros2_interface
max_serialized_size_ModbusMasterParam(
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


  // Member: type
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

  // Member: start_addr
  {
    size_t array_size = 1;

    last_member_size = array_size * sizeof(uint8_t);
    current_alignment += array_size * sizeof(uint8_t);
  }

  // Member: tcp
  {
    size_t array_size = 1;


    last_member_size = 0;
    for (size_t index = 0; index < array_size; ++index) {
      bool inner_full_bounded;
      bool inner_is_plain;
      size_t inner_size =
        tl_ros2_interface::msg::typesupport_fastrtps_cpp::max_serialized_size_ModbusTCPParam(
        inner_full_bounded, inner_is_plain, current_alignment);
      last_member_size += inner_size;
      current_alignment += inner_size;
      full_bounded &= inner_full_bounded;
      is_plain &= inner_is_plain;
    }
  }

  // Member: rtu
  {
    size_t array_size = 1;


    last_member_size = 0;
    for (size_t index = 0; index < array_size; ++index) {
      bool inner_full_bounded;
      bool inner_is_plain;
      size_t inner_size =
        tl_ros2_interface::msg::typesupport_fastrtps_cpp::max_serialized_size_ModbusRTUParam(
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
    using DataType = tl_ros2_interface::msg::ModbusMasterParam;
    is_plain =
      (
      offsetof(DataType, rtu) +
      last_member_size
      ) == ret_val;
  }

  return ret_val;
}

static bool _ModbusMasterParam__cdr_serialize(
  const void * untyped_ros_message,
  eprosima::fastcdr::Cdr & cdr)
{
  auto typed_message =
    static_cast<const tl_ros2_interface::msg::ModbusMasterParam *>(
    untyped_ros_message);
  return cdr_serialize(*typed_message, cdr);
}

static bool _ModbusMasterParam__cdr_deserialize(
  eprosima::fastcdr::Cdr & cdr,
  void * untyped_ros_message)
{
  auto typed_message =
    static_cast<tl_ros2_interface::msg::ModbusMasterParam *>(
    untyped_ros_message);
  return cdr_deserialize(cdr, *typed_message);
}

static uint32_t _ModbusMasterParam__get_serialized_size(
  const void * untyped_ros_message)
{
  auto typed_message =
    static_cast<const tl_ros2_interface::msg::ModbusMasterParam *>(
    untyped_ros_message);
  return static_cast<uint32_t>(get_serialized_size(*typed_message, 0));
}

static size_t _ModbusMasterParam__max_serialized_size(char & bounds_info)
{
  bool full_bounded;
  bool is_plain;
  size_t ret_val;

  ret_val = max_serialized_size_ModbusMasterParam(full_bounded, is_plain, 0);

  bounds_info =
    is_plain ? ROSIDL_TYPESUPPORT_FASTRTPS_PLAIN_TYPE :
    full_bounded ? ROSIDL_TYPESUPPORT_FASTRTPS_BOUNDED_TYPE : ROSIDL_TYPESUPPORT_FASTRTPS_UNBOUNDED_TYPE;
  return ret_val;
}

static message_type_support_callbacks_t _ModbusMasterParam__callbacks = {
  "tl_ros2_interface::msg",
  "ModbusMasterParam",
  _ModbusMasterParam__cdr_serialize,
  _ModbusMasterParam__cdr_deserialize,
  _ModbusMasterParam__get_serialized_size,
  _ModbusMasterParam__max_serialized_size
};

static rosidl_message_type_support_t _ModbusMasterParam__handle = {
  rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
  &_ModbusMasterParam__callbacks,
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
get_message_type_support_handle<tl_ros2_interface::msg::ModbusMasterParam>()
{
  return &tl_ros2_interface::msg::typesupport_fastrtps_cpp::_ModbusMasterParam__handle;
}

}  // namespace rosidl_typesupport_fastrtps_cpp

#ifdef __cplusplus
extern "C"
{
#endif

const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, tl_ros2_interface, msg, ModbusMasterParam)() {
  return &tl_ros2_interface::msg::typesupport_fastrtps_cpp::_ModbusMasterParam__handle;
}

#ifdef __cplusplus
}
#endif
