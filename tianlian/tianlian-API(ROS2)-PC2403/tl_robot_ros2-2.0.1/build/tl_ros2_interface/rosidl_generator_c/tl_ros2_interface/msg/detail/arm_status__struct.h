// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ArmStatus.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ARM_STATUS__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ARM_STATUS__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'stamp'
#include "builtin_interfaces/msg/detail/time__struct.h"
// Member 'run_state'
#include "rosidl_runtime_c/string.h"

/// Struct defined in msg/ArmStatus in the package tl_ros2_interface.
/**
  * 机械臂运行状态
 */
typedef struct tl_ros2_interface__msg__ArmStatus
{
  builtin_interfaces__msg__Time stamp;
  rosidl_runtime_c__String run_state;
} tl_ros2_interface__msg__ArmStatus;

// Struct for a sequence of tl_ros2_interface__msg__ArmStatus.
typedef struct tl_ros2_interface__msg__ArmStatus__Sequence
{
  tl_ros2_interface__msg__ArmStatus * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ArmStatus__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ARM_STATUS__STRUCT_H_
