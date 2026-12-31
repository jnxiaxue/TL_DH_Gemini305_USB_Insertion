// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetCurrentMotorTorque.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_MOTOR_TORQUE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_MOTOR_TORQUE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetCurrentMotorTorque in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetCurrentMotorTorque_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetCurrentMotorTorque_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetCurrentMotorTorque_Request.
typedef struct tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence
{
  tl_ros2_interface__srv__GetCurrentMotorTorque_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetCurrentMotorTorque_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'motor_torque'
// Member 'motor_torque_sync'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/GetCurrentMotorTorque in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetCurrentMotorTorque_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 单位: %（机器人扭矩，长度 7）
  rosidl_runtime_c__int32__Sequence motor_torque;
  /// 单位: %（外部轴扭矩，长度 5）
  rosidl_runtime_c__int32__Sequence motor_torque_sync;
} tl_ros2_interface__srv__GetCurrentMotorTorque_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetCurrentMotorTorque_Response.
typedef struct tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence
{
  tl_ros2_interface__srv__GetCurrentMotorTorque_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetCurrentMotorTorque_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_MOTOR_TORQUE__STRUCT_H_
