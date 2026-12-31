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
  * 用途：话题载荷（/tcp_pose 发布）；同时作为 srv 嵌套参数（SetUserCoord.pos）。
  * 单位遵循 REP 103：位置 m、姿态 rad。
 */
typedef struct tl_ros2_interface__msg__CartesianPose
{
  /// 时间戳与参考坐标系（/tcp_pose 为 base_link）
  std_msgs__msg__Header header;
  /// 位置，单位：m
  geometry_msgs__msg__Point position;
  /// 姿态欧拉角，XYZ 外旋，单位：rad
  geometry_msgs__msg__Vector3 rpy;
  /// 冗余臂角 ψ，单位：rad（6 轴为 0；7 轴无定义时可能为 NaN；逆解约束语义见 Ik.srv；SetUserCoord 未使用）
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
