// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetCurrentMode.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_MODE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_MODE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetCurrentMode in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetCurrentMode_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetCurrentMode_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetCurrentMode_Request.
typedef struct tl_ros2_interface__srv__GetCurrentMode_Request__Sequence
{
  tl_ros2_interface__srv__GetCurrentMode_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetCurrentMode_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/GetCurrentMode in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetCurrentMode_Response
{
  /// 当前模式：0=示教 1=远程 2=运行
  int32_t mode;
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__GetCurrentMode_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetCurrentMode_Response.
typedef struct tl_ros2_interface__srv__GetCurrentMode_Response__Sequence
{
  tl_ros2_interface__srv__GetCurrentMode_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetCurrentMode_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_MODE__STRUCT_H_
