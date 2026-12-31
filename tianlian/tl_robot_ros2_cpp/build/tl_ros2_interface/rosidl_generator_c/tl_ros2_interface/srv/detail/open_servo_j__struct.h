// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/OpenServoJ.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'vmax'
// Member 'amax'
// Member 'jmax'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/OpenServoJ in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__OpenServoJ_Request
{
  /// 各轴最大速度，固定 7 元素，单位：rad/s
  rosidl_runtime_c__double__Sequence vmax;
  /// 各轴最大加速度，固定 7 元素，单位：rad/s²
  rosidl_runtime_c__double__Sequence amax;
  /// 各轴最大加加速度，固定 7 元素，单位：rad/s³
  rosidl_runtime_c__double__Sequence jmax;
} tl_ros2_interface__srv__OpenServoJ_Request;

// Struct for a sequence of tl_ros2_interface__srv__OpenServoJ_Request.
typedef struct tl_ros2_interface__srv__OpenServoJ_Request__Sequence
{
  tl_ros2_interface__srv__OpenServoJ_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__OpenServoJ_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/OpenServoJ in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__OpenServoJ_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__OpenServoJ_Response;

// Struct for a sequence of tl_ros2_interface__srv__OpenServoJ_Response.
typedef struct tl_ros2_interface__srv__OpenServoJ_Response__Sequence
{
  tl_ros2_interface__srv__OpenServoJ_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__OpenServoJ_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_J__STRUCT_H_
