// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'alpha'
// Member 'a'
// Member 'theta'
// Member 'd'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in msg/RobotDHParam in the package tl_ros2_interface.
/**
  * 机器人DH参数（新SDK: 标准DH参数）
  * 用途：仅作 srv 嵌套参数（GetDHParam.param），不发布话题。
  * 对应 SDK tl::RobotDHParam：alpha[6]/a[6]/theta[6]/d[6]/eulerAngle/mountingAngle
  * 单位遵循 REP 103：角度 rad、长度 m；驱动在边界换算到 SDK 的 deg / mm。
 */
typedef struct tl_ros2_interface__msg__RobotDHParam
{
  /// 1-6轴DH参数alpha，数组长度 6，单位：rad
  rosidl_runtime_c__double__Sequence alpha;
  /// 1-6轴DH参数a，数组长度 6，单位：m
  rosidl_runtime_c__double__Sequence a;
  /// 1-6轴DH参数theta，数组长度 6，单位：rad
  rosidl_runtime_c__double__Sequence theta;
  /// 1-6轴DH参数d，数组长度 6，单位：m
  rosidl_runtime_c__double__Sequence d;
  /// 欧拉角模式
  int32_t euler_angle;
  /// 机器人安装角度，单位：rad
  double mounting_angle;
} tl_ros2_interface__msg__RobotDHParam;

// Struct for a sequence of tl_ros2_interface__msg__RobotDHParam.
typedef struct tl_ros2_interface__msg__RobotDHParam__Sequence
{
  tl_ros2_interface__msg__RobotDHParam * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__RobotDHParam__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__STRUCT_H_
