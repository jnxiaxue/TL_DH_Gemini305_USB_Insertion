// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/CartesianPose.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__CARTESIAN_POSE__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__CARTESIAN_POSE__STRUCT_H_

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
// Member 'position'
#include "geometry_msgs/msg/detail/point__struct.h"
// Member 'rpy'
#include "geometry_msgs/msg/detail/vector3__struct.h"

/// Struct defined in msg/CartesianPose in the package tl_ros2_interface.
/**
  * 直角坐标系位姿
  * 单位约定：position 为 mm（本仓库笛卡尔位置采用 mm，非 ROS 惯例的 m）；rpy / arm_angle 为 rad
 */
typedef struct tl_ros2_interface__msg__CartesianPose
{
  std_msgs__msg__Header header;
  /// 单位: mm（x/y/z 均为 mm，SDK coord=1 原值透传）
  geometry_msgs__msg__Point position;
  /// 单位: rad（绕 X/Y/Z 轴姿态角）
  geometry_msgs__msg__Vector3 rpy;
  /// 单位: rad（冗余臂角）
  double arm_angle;
} tl_ros2_interface__msg__CartesianPose;

// Struct for a sequence of tl_ros2_interface__msg__CartesianPose.
typedef struct tl_ros2_interface__msg__CartesianPose__Sequence
{
  tl_ros2_interface__msg__CartesianPose * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__CartesianPose__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__CARTESIAN_POSE__STRUCT_H_
