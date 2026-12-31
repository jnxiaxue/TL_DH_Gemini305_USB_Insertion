// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ObjectInfo.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'type'
#include "rosidl_runtime_c/string.h"
// Member 'pos'
#include "geometry_msgs/msg/detail/point_stamped__struct.h"

/// Struct defined in msg/ObjectInfo in the package tl_ros2_interface.
/**
  * 目标检测结果
 */
typedef struct tl_ros2_interface__msg__ObjectInfo
{
  rosidl_runtime_c__String type;
  /// 目标位置（tl_driver 未接线，单位由发布方定义）
  geometry_msgs__msg__PointStamped pos;
} tl_ros2_interface__msg__ObjectInfo;

// Struct for a sequence of tl_ros2_interface__msg__ObjectInfo.
typedef struct tl_ros2_interface__msg__ObjectInfo__Sequence
{
  tl_ros2_interface__msg__ObjectInfo * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ObjectInfo__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__OBJECT_INFO__STRUCT_H_
