// generated from rosidl_typesupport_introspection_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:srv/OpenServoJ.idl
// generated code does not contain a copyright notice

#include "array"
#include "cstddef"
#include "string"
#include "vector"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_interface/macros.h"
#include "tl_ros2_interface/srv/detail/open_servo_j__struct.hpp"
#include "rosidl_typesupport_introspection_cpp/field_types.hpp"
#include "rosidl_typesupport_introspection_cpp/identifier.hpp"
#include "rosidl_typesupport_introspection_cpp/message_introspection.hpp"
#include "rosidl_typesupport_introspection_cpp/message_type_support_decl.hpp"
#include "rosidl_typesupport_introspection_cpp/visibility_control.h"

namespace tl_ros2_interface
{

namespace srv
{

namespace rosidl_typesupport_introspection_cpp
{

void OpenServoJ_Request_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::srv::OpenServoJ_Request(_init);
}

void OpenServoJ_Request_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::srv::OpenServoJ_Request *>(message_memory);
  typed_message->~OpenServoJ_Request();
}

size_t size_function__OpenServoJ_Request__vmax(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__OpenServoJ_Request__vmax(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__OpenServoJ_Request__vmax(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__OpenServoJ_Request__vmax(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__OpenServoJ_Request__vmax(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__OpenServoJ_Request__vmax(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__OpenServoJ_Request__vmax(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__OpenServoJ_Request__vmax(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

size_t size_function__OpenServoJ_Request__amax(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__OpenServoJ_Request__amax(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__OpenServoJ_Request__amax(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__OpenServoJ_Request__amax(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__OpenServoJ_Request__amax(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__OpenServoJ_Request__amax(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__OpenServoJ_Request__amax(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__OpenServoJ_Request__amax(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

size_t size_function__OpenServoJ_Request__jmax(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__OpenServoJ_Request__jmax(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__OpenServoJ_Request__jmax(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__OpenServoJ_Request__jmax(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__OpenServoJ_Request__jmax(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__OpenServoJ_Request__jmax(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__OpenServoJ_Request__jmax(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__OpenServoJ_Request__jmax(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember OpenServoJ_Request_message_member_array[3] = {
  {
    "vmax",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::OpenServoJ_Request, vmax),  // bytes offset in struct
    nullptr,  // default value
    size_function__OpenServoJ_Request__vmax,  // size() function pointer
    get_const_function__OpenServoJ_Request__vmax,  // get_const(index) function pointer
    get_function__OpenServoJ_Request__vmax,  // get(index) function pointer
    fetch_function__OpenServoJ_Request__vmax,  // fetch(index, &value) function pointer
    assign_function__OpenServoJ_Request__vmax,  // assign(index, value) function pointer
    resize_function__OpenServoJ_Request__vmax  // resize(index) function pointer
  },
  {
    "amax",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::OpenServoJ_Request, amax),  // bytes offset in struct
    nullptr,  // default value
    size_function__OpenServoJ_Request__amax,  // size() function pointer
    get_const_function__OpenServoJ_Request__amax,  // get_const(index) function pointer
    get_function__OpenServoJ_Request__amax,  // get(index) function pointer
    fetch_function__OpenServoJ_Request__amax,  // fetch(index, &value) function pointer
    assign_function__OpenServoJ_Request__amax,  // assign(index, value) function pointer
    resize_function__OpenServoJ_Request__amax  // resize(index) function pointer
  },
  {
    "jmax",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::OpenServoJ_Request, jmax),  // bytes offset in struct
    nullptr,  // default value
    size_function__OpenServoJ_Request__jmax,  // size() function pointer
    get_const_function__OpenServoJ_Request__jmax,  // get_const(index) function pointer
    get_function__OpenServoJ_Request__jmax,  // get(index) function pointer
    fetch_function__OpenServoJ_Request__jmax,  // fetch(index, &value) function pointer
    assign_function__OpenServoJ_Request__jmax,  // assign(index, value) function pointer
    resize_function__OpenServoJ_Request__jmax  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers OpenServoJ_Request_message_members = {
  "tl_ros2_interface::srv",  // message namespace
  "OpenServoJ_Request",  // message name
  3,  // number of fields
  sizeof(tl_ros2_interface::srv::OpenServoJ_Request),
  OpenServoJ_Request_message_member_array,  // message members
  OpenServoJ_Request_init_function,  // function to initialize message memory (memory has to be allocated)
  OpenServoJ_Request_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t OpenServoJ_Request_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &OpenServoJ_Request_message_members,
  get_message_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_introspection_cpp

}  // namespace srv

}  // namespace tl_ros2_interface


namespace rosidl_typesupport_introspection_cpp
{

template<>
ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::srv::OpenServoJ_Request>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::OpenServoJ_Request_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, OpenServoJ_Request)() {
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::OpenServoJ_Request_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif

// already included above
// #include "array"
// already included above
// #include "cstddef"
// already included above
// #include "string"
// already included above
// #include "vector"
// already included above
// #include "rosidl_runtime_c/message_type_support_struct.h"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support.hpp"
// already included above
// #include "rosidl_typesupport_interface/macros.h"
// already included above
// #include "tl_ros2_interface/srv/detail/open_servo_j__struct.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/field_types.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/identifier.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/message_introspection.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/message_type_support_decl.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/visibility_control.h"

namespace tl_ros2_interface
{

namespace srv
{

namespace rosidl_typesupport_introspection_cpp
{

void OpenServoJ_Response_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::srv::OpenServoJ_Response(_init);
}

void OpenServoJ_Response_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::srv::OpenServoJ_Response *>(message_memory);
  typed_message->~OpenServoJ_Response();
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember OpenServoJ_Response_message_member_array[2] = {
  {
    "success",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_BOOLEAN,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::OpenServoJ_Response, success),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "message",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_STRING,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::OpenServoJ_Response, message),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers OpenServoJ_Response_message_members = {
  "tl_ros2_interface::srv",  // message namespace
  "OpenServoJ_Response",  // message name
  2,  // number of fields
  sizeof(tl_ros2_interface::srv::OpenServoJ_Response),
  OpenServoJ_Response_message_member_array,  // message members
  OpenServoJ_Response_init_function,  // function to initialize message memory (memory has to be allocated)
  OpenServoJ_Response_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t OpenServoJ_Response_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &OpenServoJ_Response_message_members,
  get_message_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_introspection_cpp

}  // namespace srv

}  // namespace tl_ros2_interface


namespace rosidl_typesupport_introspection_cpp
{

template<>
ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::srv::OpenServoJ_Response>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::OpenServoJ_Response_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, OpenServoJ_Response)() {
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::OpenServoJ_Response_message_type_support_handle;
}

#ifdef __cplusplus
}
#endif

#include "rosidl_runtime_c/service_type_support_struct.h"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_cpp/service_type_support.hpp"
// already included above
// #include "rosidl_typesupport_interface/macros.h"
// already included above
// #include "rosidl_typesupport_introspection_cpp/visibility_control.h"
// already included above
// #include "tl_ros2_interface/srv/detail/open_servo_j__struct.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/identifier.hpp"
// already included above
// #include "rosidl_typesupport_introspection_cpp/message_type_support_decl.hpp"
#include "rosidl_typesupport_introspection_cpp/service_introspection.hpp"
#include "rosidl_typesupport_introspection_cpp/service_type_support_decl.hpp"

namespace tl_ros2_interface
{

namespace srv
{

namespace rosidl_typesupport_introspection_cpp
{

// this is intentionally not const to allow initialization later to prevent an initialization race
static ::rosidl_typesupport_introspection_cpp::ServiceMembers OpenServoJ_service_members = {
  "tl_ros2_interface::srv",  // service namespace
  "OpenServoJ",  // service name
  // these two fields are initialized below on the first access
  // see get_service_type_support_handle<tl_ros2_interface::srv::OpenServoJ>()
  nullptr,  // request message
  nullptr  // response message
};

static const rosidl_service_type_support_t OpenServoJ_service_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &OpenServoJ_service_members,
  get_service_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_introspection_cpp

}  // namespace srv

}  // namespace tl_ros2_interface


namespace rosidl_typesupport_introspection_cpp
{

template<>
ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_service_type_support_t *
get_service_type_support_handle<tl_ros2_interface::srv::OpenServoJ>()
{
  // get a handle to the value to be returned
  auto service_type_support =
    &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::OpenServoJ_service_type_support_handle;
  // get a non-const and properly typed version of the data void *
  auto service_members = const_cast<::rosidl_typesupport_introspection_cpp::ServiceMembers *>(
    static_cast<const ::rosidl_typesupport_introspection_cpp::ServiceMembers *>(
      service_type_support->data));
  // make sure that both the request_members_ and the response_members_ are initialized
  // if they are not, initialize them
  if (
    service_members->request_members_ == nullptr ||
    service_members->response_members_ == nullptr)
  {
    // initialize the request_members_ with the static function from the external library
    service_members->request_members_ = static_cast<
      const ::rosidl_typesupport_introspection_cpp::MessageMembers *
      >(
      ::rosidl_typesupport_introspection_cpp::get_message_type_support_handle<
        ::tl_ros2_interface::srv::OpenServoJ_Request
      >()->data
      );
    // initialize the response_members_ with the static function from the external library
    service_members->response_members_ = static_cast<
      const ::rosidl_typesupport_introspection_cpp::MessageMembers *
      >(
      ::rosidl_typesupport_introspection_cpp::get_message_type_support_handle<
        ::tl_ros2_interface::srv::OpenServoJ_Response
      >()->data
      );
  }
  // finally return the properly initialized service_type_support handle
  return service_type_support;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_service_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, OpenServoJ)() {
  return ::rosidl_typesupport_introspection_cpp::get_service_type_support_handle<tl_ros2_interface::srv::OpenServoJ>();
}

#ifdef __cplusplus
}
#endif
