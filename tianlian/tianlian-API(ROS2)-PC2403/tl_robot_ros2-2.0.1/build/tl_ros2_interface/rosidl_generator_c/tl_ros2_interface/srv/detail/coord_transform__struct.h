// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/CoordTransform.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'origin_pos'
// Member 'reference_pos'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/CoordTransform in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__CoordTransform_Request
{
  /// 原坐标系：0=关节 1=直角 2=工具 3=用户
  int32_t origin_coord;
  /// 目标坐标系：0=关节 1=直角 2=工具 3=用户
  int32_t target_coord;
  /// 形态
  int32_t form;
  /// 待转换坐标值 [0..6]：origin_coord=0 时为单位 度 的关节角；=1/2/3 时 [0..2] 单位: mm、[3..5] 单位: rad
  rosidl_runtime_c__double__Sequence origin_pos;
  /// 参考点（单位口径同 origin_pos）
  rosidl_runtime_c__double__Sequence reference_pos;
} tl_ros2_interface__srv__CoordTransform_Request;

// Struct for a sequence of tl_ros2_interface__srv__CoordTransform_Request.
typedef struct tl_ros2_interface__srv__CoordTransform_Request__Sequence
{
  tl_ros2_interface__srv__CoordTransform_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__CoordTransform_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'target_pos'
// already included above
// #include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/CoordTransform in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__CoordTransform_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 转换后的坐标值，单位口径同 origin_pos（关节 度 / 位置 mm + 姿态 rad）
  rosidl_runtime_c__double__Sequence target_pos;
} tl_ros2_interface__srv__CoordTransform_Response;

// Struct for a sequence of tl_ros2_interface__srv__CoordTransform_Response.
typedef struct tl_ros2_interface__srv__CoordTransform_Response__Sequence
{
  tl_ros2_interface__srv__CoordTransform_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__CoordTransform_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__STRUCT_H_
