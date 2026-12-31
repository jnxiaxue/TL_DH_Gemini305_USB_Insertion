// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/SetControllerIP.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'name'
// Member 'addr'
// Member 'gateway'
// Member 'dns'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/SetControllerIP in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__SetControllerIP_Request
{
  /// 网口名称（如 "eth0"）
  rosidl_runtime_c__String name;
  /// IP 地址
  rosidl_runtime_c__String addr;
  /// 网关地址
  rosidl_runtime_c__String gateway;
  /// DNS 地址
  rosidl_runtime_c__String dns;
} tl_ros2_interface__srv__SetControllerIP_Request;

// Struct for a sequence of tl_ros2_interface__srv__SetControllerIP_Request.
typedef struct tl_ros2_interface__srv__SetControllerIP_Request__Sequence
{
  tl_ros2_interface__srv__SetControllerIP_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__SetControllerIP_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in srv/SetControllerIP in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__SetControllerIP_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__SetControllerIP_Response;

// Struct for a sequence of tl_ros2_interface__srv__SetControllerIP_Response.
typedef struct tl_ros2_interface__srv__SetControllerIP_Response__Sequence
{
  tl_ros2_interface__srv__SetControllerIP_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__SetControllerIP_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_CONTROLLER_IP__STRUCT_H_
