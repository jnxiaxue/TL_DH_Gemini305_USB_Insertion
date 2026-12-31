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
  * 单位约定：pos_sw_limit / neg_sw_limit 为 度；各转速与额定速度字段为 度/s。
 */
typedef struct tl_ros2_interface__msg__RobotJointParam
{
  /// 无量纲（减速比）
  double reduction_ratio;
  /// 编码器位数
  int32_t encoder_resolution;
  /// 单位: 度（轴正限位）
  double pos_sw_limit;
  /// 单位: 度（轴反限位）
  double neg_sw_limit;
  /// 单位: 度/s（电机额定正转速）
  double rated_rot_speed;
  /// 单位: 度/s（电机额定反转速）
  double rated_derot_speed;
  /// 单位: 度/s（电机最大正转速）
  double max_rot_speed;
  /// 单位: 度/s（电机最大反转速）
  double max_derot_speed;
  /// 单位: 度/s（额定正速度）
  double rated_vel;
  /// 单位: 度/s（额定反速度）
  double rated_devel;
  /// 最大加速度（SDK 头未标注单位）
  double max_acc;
  /// 最大减速度（SDK 头未标注单位）
  double max_dec;
  /// 模型方向：1=正向 -1=反向（无量纲）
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
