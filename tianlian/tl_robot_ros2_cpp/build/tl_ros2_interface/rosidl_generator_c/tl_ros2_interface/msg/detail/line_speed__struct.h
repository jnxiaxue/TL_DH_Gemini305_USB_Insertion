// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/LineSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'header'
#include "std_msgs/msg/detail/header__struct.h"

/// Struct defined in msg/LineSpeed in the package tl_ros2_interface.
/**
  * 末端线速度（/tl_driver/line_speed，默认 10 Hz，line_speed_rate 可配）
  * 数据源为控制器 6001 端口的同步查询；单位 m/s。
 */
typedef struct tl_ros2_interface__msg__LineSpeed
{
  std_msgs__msg__Header header;
  /// 末端线速度，单位：m/s；查询失败时该周期不发布，字段保持上一次有效值
  double line_speed;
} tl_ros2_interface__msg__LineSpeed;

// Struct for a sequence of tl_ros2_interface__msg__LineSpeed.
typedef struct tl_ros2_interface__msg__LineSpeed__Sequence
{
  tl_ros2_interface__msg__LineSpeed * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__LineSpeed__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__LINE_SPEED__STRUCT_H_
