// generated from rosidl_typesupport_cpp/resource/idl__type_support.cpp.em
// with input from tl_ros2_interface:srv/GetCurrentCoord.idl
// generated code does not contain a copyright notice

#include "cstddef"
#include "rosidl_runtime_c/message_type_support_struct.h"
#include "tl_ros2_interface/srv/detail/get_current_coord__struct.hpp"
#include "rosidl_typesupport_cpp/identifier.hpp"
#include "rosidl_typesupport_cpp/message_type_support.hpp"
#include "rosidl_typesupport_c/type_support_map.h"
#include "rosidl_typesupport_cpp/message_type_support_dispatch.hpp"
#include "rosidl_typesupport_cpp/visibility_control.h"
#include "rosidl_typesupport_interface/macros.h"

namespace tl_ros2_interface
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _GetCurrentCoord_Request_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _GetCurrentCoord_Request_type_support_ids_t;

static const _GetCurrentCoord_Request_type_support_ids_t _GetCurrentCoord_Request_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  }
};

typedef struct _GetCurrentCoord_Request_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _GetCurrentCoord_Request_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _GetCurrentCoord_Request_type_support_symbol_names_t _GetCurrentCoord_Request_message_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, tl_ros2_interface, srv, GetCurrentCoord_Request)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, GetCurrentCoord_Request)),
  }
};

typedef struct _GetCurrentCoord_Request_type_support_data_t
{
  void * data[2];
} _GetCurrentCoord_Request_type_support_data_t;

static _GetCurrentCoord_Request_type_support_data_t _GetCurrentCoord_Request_message_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _GetCurrentCoord_Request_message_typesupport_map = {
  2,
  "tl_ros2_interface",
  &_GetCurrentCoord_Request_message_typesupport_ids.typesupport_identifier[0],
  &_GetCurrentCoord_Request_message_typesupport_symbol_names.symbol_name[0],
  &_GetCurrentCoord_Request_message_typesupport_data.data[0],
};

static const rosidl_message_type_support_t GetCurrentCoord_Request_message_type_support_handle = {
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_GetCurrentCoord_Request_message_typesupport_map),
  ::rosidl_typesupport_cpp::get_message_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::srv::GetCurrentCoord_Request>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_cpp::GetCurrentCoord_Request_message_type_support_handle;
}

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_cpp, tl_ros2_interface, srv, GetCurrentCoord_Request)() {
  return get_message_type_support_handle<tl_ros2_interface::srv::GetCurrentCoord_Request>();
}

#ifdef __cplusplus
}
#endif
}  // namespace rosidl_typesupport_cpp

// already included above
// #include "cstddef"
// already included above
// #include "rosidl_runtime_c/message_type_support_struct.h"
// already included above
// #include "tl_ros2_interface/srv/detail/get_current_coord__struct.hpp"
// already included above
// #include "rosidl_typesupport_cpp/identifier.hpp"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support.hpp"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
// already included above
// #include "rosidl_typesupport_cpp/message_type_support_dispatch.hpp"
// already included above
// #include "rosidl_typesupport_cpp/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace tl_ros2_interface
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _GetCurrentCoord_Response_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _GetCurrentCoord_Response_type_support_ids_t;

static const _GetCurrentCoord_Response_type_support_ids_t _GetCurrentCoord_Response_message_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  }
};

typedef struct _GetCurrentCoord_Response_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _GetCurrentCoord_Response_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _GetCurrentCoord_Response_type_support_symbol_names_t _GetCurrentCoord_Response_message_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, tl_ros2_interface, srv, GetCurrentCoord_Response)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, GetCurrentCoord_Response)),
  }
};

typedef struct _GetCurrentCoord_Response_type_support_data_t
{
  void * data[2];
} _GetCurrentCoord_Response_type_support_data_t;

static _GetCurrentCoord_Response_type_support_data_t _GetCurrentCoord_Response_message_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _GetCurrentCoord_Response_message_typesupport_map = {
  2,
  "tl_ros2_interface",
  &_GetCurrentCoord_Response_message_typesupport_ids.typesupport_identifier[0],
  &_GetCurrentCoord_Response_message_typesupport_symbol_names.symbol_name[0],
  &_GetCurrentCoord_Response_message_typesupport_data.data[0],
};

static const rosidl_message_type_support_t GetCurrentCoord_Response_message_type_support_handle = {
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_GetCurrentCoord_Response_message_typesupport_map),
  ::rosidl_typesupport_cpp::get_message_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
get_message_type_support_handle<tl_ros2_interface::srv::GetCurrentCoord_Response>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_cpp::GetCurrentCoord_Response_message_type_support_handle;
}

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_message_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__MESSAGE_SYMBOL_NAME(rosidl_typesupport_cpp, tl_ros2_interface, srv, GetCurrentCoord_Response)() {
  return get_message_type_support_handle<tl_ros2_interface::srv::GetCurrentCoord_Response>();
}

#ifdef __cplusplus
}
#endif
}  // namespace rosidl_typesupport_cpp

// already included above
// #include "cstddef"
#include "rosidl_runtime_c/service_type_support_struct.h"
// already included above
// #include "tl_ros2_interface/srv/detail/get_current_coord__struct.hpp"
// already included above
// #include "rosidl_typesupport_cpp/identifier.hpp"
#include "rosidl_typesupport_cpp/service_type_support.hpp"
// already included above
// #include "rosidl_typesupport_c/type_support_map.h"
#include "rosidl_typesupport_cpp/service_type_support_dispatch.hpp"
// already included above
// #include "rosidl_typesupport_cpp/visibility_control.h"
// already included above
// #include "rosidl_typesupport_interface/macros.h"

namespace tl_ros2_interface
{

namespace srv
{

namespace rosidl_typesupport_cpp
{

typedef struct _GetCurrentCoord_type_support_ids_t
{
  const char * typesupport_identifier[2];
} _GetCurrentCoord_type_support_ids_t;

static const _GetCurrentCoord_type_support_ids_t _GetCurrentCoord_service_typesupport_ids = {
  {
    "rosidl_typesupport_fastrtps_cpp",  // ::rosidl_typesupport_fastrtps_cpp::typesupport_identifier,
    "rosidl_typesupport_introspection_cpp",  // ::rosidl_typesupport_introspection_cpp::typesupport_identifier,
  }
};

typedef struct _GetCurrentCoord_type_support_symbol_names_t
{
  const char * symbol_name[2];
} _GetCurrentCoord_type_support_symbol_names_t;

#define STRINGIFY_(s) #s
#define STRINGIFY(s) STRINGIFY_(s)

static const _GetCurrentCoord_type_support_symbol_names_t _GetCurrentCoord_service_typesupport_symbol_names = {
  {
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_fastrtps_cpp, tl_ros2_interface, srv, GetCurrentCoord)),
    STRINGIFY(ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_introspection_cpp, tl_ros2_interface, srv, GetCurrentCoord)),
  }
};

typedef struct _GetCurrentCoord_type_support_data_t
{
  void * data[2];
} _GetCurrentCoord_type_support_data_t;

static _GetCurrentCoord_type_support_data_t _GetCurrentCoord_service_typesupport_data = {
  {
    0,  // will store the shared library later
    0,  // will store the shared library later
  }
};

static const type_support_map_t _GetCurrentCoord_service_typesupport_map = {
  2,
  "tl_ros2_interface",
  &_GetCurrentCoord_service_typesupport_ids.typesupport_identifier[0],
  &_GetCurrentCoord_service_typesupport_symbol_names.symbol_name[0],
  &_GetCurrentCoord_service_typesupport_data.data[0],
};

static const rosidl_service_type_support_t GetCurrentCoord_service_type_support_handle = {
  ::rosidl_typesupport_cpp::typesupport_identifier,
  reinterpret_cast<const type_support_map_t *>(&_GetCurrentCoord_service_typesupport_map),
  ::rosidl_typesupport_cpp::get_service_typesupport_handle_function,
};

}  // namespace rosidl_typesupport_cpp

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_typesupport_cpp
{

template<>
ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_service_type_support_t *
get_service_type_support_handle<tl_ros2_interface::srv::GetCurrentCoord>()
{
  return &::tl_ros2_interface::srv::rosidl_typesupport_cpp::GetCurrentCoord_service_type_support_handle;
}

}  // namespace rosidl_typesupport_cpp

#ifdef __cplusplus
extern "C"
{
#endif

ROSIDL_TYPESUPPORT_CPP_PUBLIC
const rosidl_service_type_support_t *
ROSIDL_TYPESUPPORT_INTERFACE__SERVICE_SYMBOL_NAME(rosidl_typesupport_cpp, tl_ros2_interface, srv, GetCurrentCoord)() {
  return ::rosidl_typesupport_cpp::get_service_type_support_handle<tl_ros2_interface::srv::GetCurrentCoord>();
}

#ifdef __cplusplus
}
#endif
