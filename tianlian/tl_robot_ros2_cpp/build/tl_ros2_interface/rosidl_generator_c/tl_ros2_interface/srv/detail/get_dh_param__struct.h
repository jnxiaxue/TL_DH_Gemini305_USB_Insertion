// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_DH_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_DH_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetDHParam in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetDHParam_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetDHParam_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetDHParam_Request.
typedef struct tl_ros2_interface__srv__GetDHParam_Request__Sequence
{
  tl_ros2_interface__srv__GetDHParam_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetDHParam_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'param'
#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.h"

/// Struct defined in srv/GetDHParam in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetDHParam_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// DH 参数（单位见 RobotDHParam.msg）
  tl_ros2_interface__msg__RobotDHParam param;
} tl_ros2_interface__srv__GetDHParam_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetDHParam_Response.
typedef struct tl_ros2_interface__srv__GetDHParam_Response__Sequence
{
  tl_ros2_interface__srv__GetDHParam_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetDHParam_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_DH_PARAM__STRUCT_H_
