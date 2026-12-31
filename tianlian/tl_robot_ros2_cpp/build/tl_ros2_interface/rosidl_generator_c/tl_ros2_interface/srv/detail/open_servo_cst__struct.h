// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/OpenServoCst.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/OpenServoCst in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__OpenServoCst_Request
{
  /// false（默认值）= 开启重力补偿；true = 关闭
  bool disable_gravity_compensation;
} tl_ros2_interface__srv__OpenServoCst_Request;

// Struct for a sequence of tl_ros2_interface__srv__OpenServoCst_Request.
typedef struct tl_ros2_interface__srv__OpenServoCst_Request__Sequence
{
  tl_ros2_interface__srv__OpenServoCst_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__OpenServoCst_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/OpenServoCst in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__OpenServoCst_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__OpenServoCst_Response;

// Struct for a sequence of tl_ros2_interface__srv__OpenServoCst_Response.
typedef struct tl_ros2_interface__srv__OpenServoCst_Response__Sequence
{
  tl_ros2_interface__srv__OpenServoCst_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__OpenServoCst_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__OPEN_SERVO_CST__STRUCT_H_
