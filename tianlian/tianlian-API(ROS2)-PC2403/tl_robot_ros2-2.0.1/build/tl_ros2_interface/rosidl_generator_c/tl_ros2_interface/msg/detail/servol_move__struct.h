// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ServolMove.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'target_pose'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in msg/ServolMove in the package tl_ros2_interface.
/**
  * ServoL 笛卡尔空间直线伺服运动指令
  * 前置条件：需先调用 open_servoj 打开关节跟踪模式
  * 每次收到该话题消息，节点自动获取当前位姿，插值并 IK 转为关节角后通过 servoj 发送
  * 单位约定：位置为 mm（本仓库采用 mm，非 ROS 惯例的 m）；姿态为 rad
 */
typedef struct tl_ros2_interface__msg__ServolMove
{
  /// [x, y, z, rx, ry, rz] 目标笛卡尔位姿：x/y/z 单位: mm，rx/ry/rz 单位: rad
  rosidl_runtime_c__double__Sequence target_pose;
  /// 插值步长 单位: mm；相邻插值点之间的最大笛卡尔距离，驱动内默认 2.0（传入 ≤0 时取默认）
  double step_size;
  /// 坐标系：1=基座标系(Base) 2=工具坐标系(Tool) 3=用户坐标系(User)；target_pose 位置 mm、姿态 rad
  int32_t coord;
} tl_ros2_interface__msg__ServolMove;

// Struct for a sequence of tl_ros2_interface__msg__ServolMove.
typedef struct tl_ros2_interface__msg__ServolMove__Sequence
{
  tl_ros2_interface__msg__ServolMove * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ServolMove__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__STRUCT_H_
