// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetMotorCurrent.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_MOTOR_CURRENT__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_MOTOR_CURRENT__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetMotorCurrent in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetMotorCurrent_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetMotorCurrent_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetMotorCurrent_Request.
typedef struct tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence
{
  tl_ros2_interface__srv__GetMotorCurrent_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetMotorCurrent_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'motor_current'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/GetMotorCurrent in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetMotorCurrent_Response
{
  bool success;
  rosidl_runtime_c__String message;
  rosidl_runtime_c__double__Sequence motor_current;
} tl_ros2_interface__srv__GetMotorCurrent_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetMotorCurrent_Response.
typedef struct tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence
{
  tl_ros2_interface__srv__GetMotorCurrent_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetMotorCurrent_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_MOTOR_CURRENT__STRUCT_H_
