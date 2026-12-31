// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetCoordNum.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_COORD_NUM__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_COORD_NUM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetCoordNum in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetCoordNum_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetCoordNum_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetCoordNum_Request.
typedef struct tl_ros2_interface__srv__GetCoordNum_Request__Sequence
{
  tl_ros2_interface__srv__GetCoordNum_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetCoordNum_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/GetCoordNum in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetCoordNum_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 当前工具坐标系编号
  int32_t tool_num;
  /// 当前用户坐标系编号
  int32_t user_num;
} tl_ros2_interface__srv__GetCoordNum_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetCoordNum_Response.
typedef struct tl_ros2_interface__srv__GetCoordNum_Response__Sequence
{
  tl_ros2_interface__srv__GetCoordNum_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetCoordNum_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_COORD_NUM__STRUCT_H_
