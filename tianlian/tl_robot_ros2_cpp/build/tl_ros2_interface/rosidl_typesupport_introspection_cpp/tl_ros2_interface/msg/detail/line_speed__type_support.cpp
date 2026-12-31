// generated from rosidl_typesupport_introspection_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:msg/LineSpeed.idl
// generated code does not contain a copyright notice

#include "array"
#include "cstddef"
#include "string"
#include "vector"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_interface/macros.h"
#include "tl_ros2_interface/msg/detail/line_speed__struct.hpp"
#include "rosidl_typesupport_introspection_cpp/field_types.hpp"
#include "rosidl_typesupport_introspection_cpp/identifier.hpp"
#include "rosidl_typesupport_introspection_cpp/message_introspection.hpp"
#include "rosidl_typesupport_introspection_cpp/message_type_support_decl.hpp"
#include "rosidl_typesupport_introspection_cpp/visibility_control.h"

namespace tl_ros2_interface
{

namespace msg
{

namespace rosidl_typesupport_introspection_cpp
{

void LineSpeed_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::msg::LineSpeed(_init);
}

void LineSpeed_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::msg::LineSpeed *>(message_memory);
  typed_message->~LineSpeed();
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember LineSpeed_message_member_array[2] = {
  {
    "header",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_MESSAGE,  // type
    0,  // upper bound of string
    ::rosidl_typesupport_introspection_cpp::get_message_type_support_handle<std_msgs::msg::Header>(),  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::LineSpeed, header),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "line_speed",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::msg::LineSpeed, line_speed),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers LineSpeed_message_members = {
  "tl_ros2_interface::msg",  // message namespace
  "LineSpeed",  // message name
  2,  // number of fields
  sizeof(tl_ros2_interface::msg::LineSpeed),
  LineSpeed_message_member_array,  // message members
  LineSpeed_init_function,  // function to initialize message memory (memory has to be allocated)
  LineSpeed_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t LineSpeed_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &LineSpeed_message_members,
  get_message_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_introspection_cpp

}  // namespace msg

}  // namespace tl_ros2_interface


namespace rosidl_typesupport_introspection_cpp
{

template<>
ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::msg::LineSpeed>()
{
  return &::tl_ros2_interface::msg::rosidl_typesupport_introspection_cpp::LineSpeed_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, msg, LineSpeed)() {
  return &::tl_ros2_interface::msg::rosidl_typesupport_introspection_cpp::LineSpeed_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif
