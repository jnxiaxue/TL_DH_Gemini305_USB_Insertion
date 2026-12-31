// generated from rosidl_typesupport_introspection_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:srv/CoordTransform.idl
// generated code does not contain a copyright notice

#include "array"
#include "cstddef"
#include "string"
#include "vector"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_interface/macros.h"
#include "tl_ros2_interface/srv/detail/coord_transform__struct.hpp"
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

void CoordTransform_Request_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::srv::CoordTransform_Request(_init);
}

void CoordTransform_Request_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::srv::CoordTransform_Request *>(message_memory);
  typed_message->~CoordTransform_Request();
}

size_t size_function__CoordTransform_Request__origin_pos(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__CoordTransform_Request__origin_pos(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__CoordTransform_Request__origin_pos(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__CoordTransform_Request__origin_pos(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__CoordTransform_Request__origin_pos(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__CoordTransform_Request__origin_pos(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__CoordTransform_Request__origin_pos(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__CoordTransform_Request__origin_pos(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

size_t size_function__CoordTransform_Request__reference_pos(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__CoordTransform_Request__reference_pos(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__CoordTransform_Request__reference_pos(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__CoordTransform_Request__reference_pos(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__CoordTransform_Request__reference_pos(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__CoordTransform_Request__reference_pos(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__CoordTransform_Request__reference_pos(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__CoordTransform_Request__reference_pos(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember CoordTransform_Request_message_member_array[5] = {
  {
    "origin_coord",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Request, origin_coord),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "target_coord",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Request, target_coord),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "form",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_INT32,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Request, form),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "origin_pos",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Request, origin_pos),  // bytes offset in struct
    nullptr,  // default value
    size_function__CoordTransform_Request__origin_pos,  // size() function pointer
    get_const_function__CoordTransform_Request__origin_pos,  // get_const(index) function pointer
    get_function__CoordTransform_Request__origin_pos,  // get(index) function pointer
    fetch_function__CoordTransform_Request__origin_pos,  // fetch(index, &value) function pointer
    assign_function__CoordTransform_Request__origin_pos,  // assign(index, value) function pointer
    resize_function__CoordTransform_Request__origin_pos  // resize(index) function pointer
  },
  {
    "reference_pos",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Request, reference_pos),  // bytes offset in struct
    nullptr,  // default value
    size_function__CoordTransform_Request__reference_pos,  // size() function pointer
    get_const_function__CoordTransform_Request__reference_pos,  // get_const(index) function pointer
    get_function__CoordTransform_Request__reference_pos,  // get(index) function pointer
    fetch_function__CoordTransform_Request__reference_pos,  // fetch(index, &value) function pointer
    assign_function__CoordTransform_Request__reference_pos,  // assign(index, value) function pointer
    resize_function__CoordTransform_Request__reference_pos  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers CoordTransform_Request_message_members = {
  "tl_ros2_interface::srv",  // message namespace
  "CoordTransform_Request",  // message name
  5,  // number of fields
  sizeof(tl_ros2_interface::srv::CoordTransform_Request),
  CoordTransform_Request_message_member_array,  // message members
  CoordTransform_Request_init_function,  // function to initialize message memory (memory has to be allocated)
  CoordTransform_Request_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t CoordTransform_Request_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &CoordTransform_Request_message_members,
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
get_message_type_support_handle<tl_ros2_interface::srv::CoordTransform_Request>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::CoordTransform_Request_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, CoordTransform_Request)() {
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::CoordTransform_Request_message_type_support_handle;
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
// #include "tl_ros2_interface/srv/detail/coord_transform__struct.hpp"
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

void CoordTransform_Response_init_function(
  void * message_memory, rosidl_runtime_cpp::MessageInitialization _init)
{
  new (message_memory) tl_ros2_interface::srv::CoordTransform_Response(_init);
}

void CoordTransform_Response_fini_function(void * message_memory)
{
  auto typed_message = static_cast<tl_ros2_interface::srv::CoordTransform_Response *>(message_memory);
  typed_message->~CoordTransform_Response();
}

size_t size_function__CoordTransform_Response__target_pos(const void * untyped_member)
{
  const auto * member = reinterpret_cast<const std::vector<double> *>(untyped_member);
  return member->size();
}

const void * get_const_function__CoordTransform_Response__target_pos(const void * untyped_member, size_t index)
{
  const auto & member =
    *reinterpret_cast<const std::vector<double> *>(untyped_member);
  return &member[index];
}

void * get_function__CoordTransform_Response__target_pos(void * untyped_member, size_t index)
{
  auto & member =
    *reinterpret_cast<std::vector<double> *>(untyped_member);
  return &member[index];
}

void fetch_function__CoordTransform_Response__target_pos(
  const void * untyped_member, size_t index, void * untyped_value)
{
  const auto & item = *reinterpret_cast<const double *>(
    get_const_function__CoordTransform_Response__target_pos(untyped_member, index));
  auto & value = *reinterpret_cast<double *>(untyped_value);
  value = item;
}

void assign_function__CoordTransform_Response__target_pos(
  void * untyped_member, size_t index, const void * untyped_value)
{
  auto & item = *reinterpret_cast<double *>(
    get_function__CoordTransform_Response__target_pos(untyped_member, index));
  const auto & value = *reinterpret_cast<const double *>(untyped_value);
  item = value;
}

void resize_function__CoordTransform_Response__target_pos(void * untyped_member, size_t size)
{
  auto * member =
    reinterpret_cast<std::vector<double> *>(untyped_member);
  member->resize(size);
}

static const ::rosidl_typesupport_introspection_cpp::MessageMember CoordTransform_Response_message_member_array[3] = {
  {
    "success",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_BOOLEAN,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    false,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Response, success),  // bytes offset in struct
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
    offsetof(tl_ros2_interface::srv::CoordTransform_Response, message),  // bytes offset in struct
    nullptr,  // default value
    nullptr,  // size() function pointer
    nullptr,  // get_const(index) function pointer
    nullptr,  // get(index) function pointer
    nullptr,  // fetch(index, &value) function pointer
    nullptr,  // assign(index, value) function pointer
    nullptr  // resize(index) function pointer
  },
  {
    "target_pos",  // name
    ::rosidl_typesupport_introspection_cpp::ROS_TYPE_DOUBLE,  // type
    0,  // upper bound of string
    nullptr,  // members of sub message
    true,  // is array
    0,  // array size
    false,  // is upper bound
    offsetof(tl_ros2_interface::srv::CoordTransform_Response, target_pos),  // bytes offset in struct
    nullptr,  // default value
    size_function__CoordTransform_Response__target_pos,  // size() function pointer
    get_const_function__CoordTransform_Response__target_pos,  // get_const(index) function pointer
    get_function__CoordTransform_Response__target_pos,  // get(index) function pointer
    fetch_function__CoordTransform_Response__target_pos,  // fetch(index, &value) function pointer
    assign_function__CoordTransform_Response__target_pos,  // assign(index, value) function pointer
    resize_function__CoordTransform_Response__target_pos  // resize(index) function pointer
  }
};

static const ::rosidl_typesupport_introspection_cpp::MessageMembers CoordTransform_Response_message_members = {
  "tl_ros2_interface::srv",  // message namespace
  "CoordTransform_Response",  // message name
  3,  // number of fields
  sizeof(tl_ros2_interface::srv::CoordTransform_Response),
  CoordTransform_Response_message_member_array,  // message members
  CoordTransform_Response_init_function,  // function to initialize message memory (memory has to be allocated)
  CoordTransform_Response_fini_function  // function to terminate message instance (will not free memory)
};

static const rosidl_message_type_support_t CoordTransform_Response_message_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &CoordTransform_Response_message_members,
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
get_message_type_support_handle<tl_ros2_interface::srv::CoordTransform_Response>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::CoordTransform_Response_message_type_support_handle;
}

}  // namespace rosidl_typesupport_introspection_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_INTROSPECTION_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, CoordTransform_Response)() {
  return &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::CoordTransform_Response_message_type_support_handle;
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
// #include "tl_ros2_interface/srv/detail/coord_transform__struct.hpp"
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
static ::rosidl_typesupport_introspection_cpp::ServiceMembers CoordTransform_service_members = {
  "tl_ros2_interface::srv",  // service namespace
  "CoordTransform",  // service name
  // these two fields are initialized below on the first access
  // see get_service_type_support_handle<tl_ros2_interface::srv::CoordTransform>()
  nullptr,  // request message
  nullptr  // response message
};

static const rosidl_service_type_support_t CoordTransform_service_type_support_handle = {
  ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  &CoordTransform_service_members,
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
get_service_type_support_handle<tl_ros2_interface::srv::CoordTransform>()
{
  // get a handle to the value to be returned
  auto service_type_support =
    &::tl_ros2_interface::srv::rosidl_typesupport_introspection_cpp::CoordTransform_service_type_support_handle;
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
        ::tl_ros2_interface::srv::CoordTransform_Request
      >()->data
      );
    // initialize the response_members_ with the static function from the external library
    service_members->response_members_ = static_cast<
      const ::rosidl_typesupport_introspection_cpp::MessageMembers *
      >(
      ::rosidl_typesupport_introspection_cpp::get_message_type_support_handle<
        ::tl_ros2_interface::srv::CoordTransform_Response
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
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, CoordTransform)() {
  return ::rosidl_typesupport_introspection_cpp::get_service_type_support_handle<tl_ros2_interface::srv::CoordTransform>();
}

#ifdef __cplusplus
}
#endif
