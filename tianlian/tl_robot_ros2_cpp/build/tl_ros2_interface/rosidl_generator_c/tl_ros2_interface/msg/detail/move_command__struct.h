// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in msg/MoveCommand in the package tl_ros2_interface.
/**
  * 运动指令
  * 用途：Move action goal 载荷；同时作为 srv 嵌套参数（QueueMotionMoveJ.cmd）。
  * 单位遵循 REP 103：关节角 rad、笛卡尔位置 m、姿态 rad；驱动在边界换算到控制器单位。
  * target_pos_value 定长 14 维（与 SDK tl::MoveCmd::targetPosValue 一致：前 7 位本体、后 7 位外部轴）：
  *   coord = 0（关节）：[0..6] 为目标关节角（rad），按轴数填写、其余置 0；
  *   coord = 1/2/3（直角/工具/用户）：[0]X(m) [1]Y(m) [2]Z(m) [3]RX(rad) [4]RY(rad) [5]RZ(rad) [6]冗余臂角(rad)；
  *   [7..13] 为外部轴点位，单位随外部轴类型，按 SDK 原值透传，几轴填几位、其余置 0。
 */
typedef struct tl_ros2_interface__msg__MoveCommand
{
  /// 目标点位：布局与单位见文件头
  double target_pos_value[14];
  /// 坐标系：0=关节（rad）1=直角 2=工具 3=用户（1/2/3 时位置 m、姿态 rad）
  int32_t coord;
  /// 速度：MOVJ 为 %（0<v≤100）；MOVL 为 m/s（0<v≤1）
  double velocity;
  /// 外部轴同步速度：与 velocity 同口径（MOVJ %；MOVL m/s）
  double velocity_sync;
  /// 加速度百分比，范围 (0,100]
  double acc;
  /// 减速度百分比，范围 (0,100]
  double dec;
  /// 平滑过渡等级：0=精确到达，范围 [0,5]
  int32_t pl;
  /// 工具坐标系编号
  int32_t tool_num;
  /// 用户坐标系编号
  int32_t user_num;
  /// 外部轴是否同步
  bool para_sync;
} tl_ros2_interface__msg__MoveCommand;

// Struct for a sequence of tl_ros2_interface__msg__MoveCommand.
typedef struct tl_ros2_interface__msg__MoveCommand__Sequence
{
  tl_ros2_interface__msg__MoveCommand * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__MoveCommand__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__STRUCT_H_
