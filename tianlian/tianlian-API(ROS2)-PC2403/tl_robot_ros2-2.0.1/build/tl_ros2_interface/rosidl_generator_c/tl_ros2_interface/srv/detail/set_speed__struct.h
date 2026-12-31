// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/SetSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_SPEED__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_SPEED__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/SetSpeed in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__SetSpeed_Request
{
  /// 单位: %（范围 0~100，tl_driver 侧校验）
  double speed;
} tl_ros2_interface__srv__SetSpeed_Request;

// Struct for a sequence of tl_ros2_interface__srv__SetSpeed_Request.
typedef struct tl_ros2_interface__srv__SetSpeed_Request__Sequence
{
  tl_ros2_interface__srv__SetSpeed_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__SetSpeed_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/SetSpeed in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__SetSpeed_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__SetSpeed_Response;

// Struct for a sequence of tl_ros2_interface__srv__SetSpeed_Response.
typedef struct tl_ros2_interface__srv__SetSpeed_Response__Sequence
{
  tl_ros2_interface__srv__SetSpeed_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__SetSpeed_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_SPEED__STRUCT_H_
