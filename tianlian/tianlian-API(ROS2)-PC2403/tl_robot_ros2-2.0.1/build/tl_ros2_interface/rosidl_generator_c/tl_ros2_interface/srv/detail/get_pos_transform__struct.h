// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetPosTransform.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_TRANSFORM__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_TRANSFORM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'input'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/GetPosTransform in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetPosTransform_Request
{
  /// 输入姿态量：欧拉角 单位: rad；四元数/旋转矩阵分量 无量纲
  rosidl_runtime_c__double__Sequence input;
} tl_ros2_interface__srv__GetPosTransform_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetPosTransform_Request.
typedef struct tl_ros2_interface__srv__GetPosTransform_Request__Sequence
{
  tl_ros2_interface__srv__GetPosTransform_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetPosTransform_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'output'
// already included above
// #include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/GetPosTransform in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetPosTransform_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 输出姿态量：欧拉角 单位: rad；四元数/旋转矩阵分量 无量纲
  rosidl_runtime_c__double__Sequence output;
} tl_ros2_interface__srv__GetPosTransform_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetPosTransform_Response.
typedef struct tl_ros2_interface__srv__GetPosTransform_Response__Sequence
{
  tl_ros2_interface__srv__GetPosTransform_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetPosTransform_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_TRANSFORM__STRUCT_H_
