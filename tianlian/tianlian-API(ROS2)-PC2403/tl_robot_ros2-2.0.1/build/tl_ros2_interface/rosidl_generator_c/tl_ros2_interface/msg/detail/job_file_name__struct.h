// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/JobFileName.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'file_name'
#include "rosidl_runtime_c/string.h"

/// Struct defined in msg/JobFileName in the package tl_ros2_interface.
/**
  * 作业文件名
 */
typedef struct tl_ros2_interface__msg__JobFileName
{
  rosidl_runtime_c__String__Sequence file_name;
} tl_ros2_interface__msg__JobFileName;

// Struct for a sequence of tl_ros2_interface__msg__JobFileName.
typedef struct tl_ros2_interface__msg__JobFileName__Sequence
{
  tl_ros2_interface__msg__JobFileName * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__JobFileName__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__STRUCT_H_
