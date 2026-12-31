// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in msg/RobotJointParam in the package tl_ros2_interface.
/**
  * 机械臂关节参数
  * 用途：仅作 srv 嵌套参数（GetRobotJointParam.param），不发布话题。
  * 单位遵循 REP 103：角度 rad、转速 rad/s、角加速度 rad/s²；驱动在边界换算到控制器单位。
 */
typedef struct tl_ros2_interface__msg__RobotJointParam
{
  /// 减速比
  double reduction_ratio;
  /// 编码器位数
  int32_t encoder_resolution;
  /// 正向软限位，单位：rad
  double pos_sw_limit;
  /// 负向软限位，单位：rad
  double neg_sw_limit;
  /// 电机额定正转速，单位：rad/s
  double rated_rot_speed;
  /// 电机额定反转速，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
  double rated_derot_speed;
  /// 电机最大正转速，单位：rad/s
  double max_rot_speed;
  /// 电机最大反转速，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
  double max_derot_speed;
  /// 额定正速度，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
  double rated_vel;
  /// 额定反速度，单位：rad/s（新 SDK 无对应字段，当前恒为 0）
  double rated_devel;
  /// 最大加速度，单位：rad/s²
  double max_acc;
  /// 最大减速度，单位：rad/s²
  double max_dec;
  /// 模型方向：1=正向，-1=反向
  int32_t direction;
} tl_ros2_interface__msg__RobotJointParam;

// Struct for a sequence of tl_ros2_interface__msg__RobotJointParam.
typedef struct tl_ros2_interface__msg__RobotJointParam__Sequence
{
  tl_ros2_interface__msg__RobotJointParam * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__RobotJointParam__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_JOINT_PARAM__STRUCT_H_
