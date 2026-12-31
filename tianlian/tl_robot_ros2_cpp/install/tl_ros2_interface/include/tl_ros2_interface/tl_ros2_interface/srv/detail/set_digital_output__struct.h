// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/SetDigitalOutput.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__SET_DIGITAL_OUTPUT__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__SET_DIGITAL_OUTPUT__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/SetDigitalOutput in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__SetDigitalOutput_Request
{
  /// 输出端口号
  int32_t port;
  /// 输出值：0=低，1=高
  int32_t value;
} tl_ros2_interface__srv__SetDigitalOutput_Request;

// Struct for a sequence of tl_ros2_interface__srv__SetDigitalOutput_Request.
typedef struct tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence
{
  tl_ros2_interface__srv__SetDigitalOutput_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__SetDigitalOutput_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/SetDigitalOutput in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__SetDigitalOutput_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__SetDigitalOutput_Response;

// Struct for a sequence of tl_ros2_interface__srv__SetDigitalOutput_Response.
typedef struct tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence
{
  tl_ros2_interface__srv__SetDigitalOutput_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__SetDigitalOutput_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__SET_DIGITAL_OUTPUT__STRUCT_H_
