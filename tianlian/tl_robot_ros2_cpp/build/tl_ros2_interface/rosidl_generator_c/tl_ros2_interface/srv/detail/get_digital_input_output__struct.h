// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetDigitalInputOutput.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_DIGITAL_INPUT_OUTPUT__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_DIGITAL_INPUT_OUTPUT__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetDigitalInputOutput in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetDigitalInputOutput_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetDigitalInputOutput_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetDigitalInputOutput_Request.
typedef struct tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence
{
  tl_ros2_interface__srv__GetDigitalInputOutput_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'input'
// Member 'output'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/GetDigitalInputOutput in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetDigitalInputOutput_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 数字输入状态（0=低，1=高）
  rosidl_runtime_c__int32__Sequence input;
  /// 数字输出状态（0=低，1=高）
  rosidl_runtime_c__int32__Sequence output;
} tl_ros2_interface__srv__GetDigitalInputOutput_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetDigitalInputOutput_Response.
typedef struct tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence
{
  tl_ros2_interface__srv__GetDigitalInputOutput_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_DIGITAL_INPUT_OUTPUT__STRUCT_H_
