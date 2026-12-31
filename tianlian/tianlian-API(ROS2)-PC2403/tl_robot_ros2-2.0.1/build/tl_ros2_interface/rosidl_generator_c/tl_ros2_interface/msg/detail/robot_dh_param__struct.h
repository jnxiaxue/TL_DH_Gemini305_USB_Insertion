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
// Member 'sp'
// Member 'tl'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in msg/RobotDHParam in the package tl_ros2_interface.
/**
  * 机器人DH参数
  * 单位约定：l1..l20、pitch、sliding_lead_value、uplift_lead_value、spray_distance、sp[3]/tl[3] 为 mm；
  * couple_coe_*、*convertion_ratio*、amplification_ratio、upside_down 无量纲；
  * 其余字段 SDK 头未标注单位，以控制器手册 / 现场核对为准。
 */
typedef struct tl_ros2_interface__msg__RobotDHParam
{
  /// 单位: mm（DH / 连杆长度参数）
  double l1;
  /// 单位: mm（DH / 连杆长度参数）
  double l2;
  /// 单位: mm（DH / 连杆长度参数）
  double l3;
  /// 单位: mm（DH / 连杆长度参数）
  double l4;
  /// 单位: mm（DH / 连杆长度参数）
  double l5;
  /// 单位: mm（DH / 连杆长度参数）
  double l6;
  /// 单位: mm（DH / 连杆长度参数）
  double l7;
  /// 单位: mm（DH / 连杆长度参数）
  double l8;
  /// 单位: mm（DH / 连杆长度参数）
  double l9;
  /// 单位: mm（DH / 连杆长度参数）
  double l10;
  /// 单位: mm（DH / 连杆长度参数）
  double l11;
  /// 单位: mm（DH / 连杆长度参数）
  double l12;
  /// 单位: mm（DH / 连杆长度参数）
  double l13;
  /// 单位: mm（DH / 连杆长度参数）
  double l14;
  /// 单位: mm（DH / 连杆长度参数）
  double l15;
  /// 单位: mm（DH / 连杆长度参数）
  double l16;
  /// 单位: mm（DH / 连杆长度参数）
  double l17;
  /// 单位: mm（DH / 连杆长度参数）
  double l18;
  /// 单位: mm（DH / 连杆长度参数）
  double l19;
  /// 单位: mm（DH / 连杆长度参数）
  double l20;
  /// 无量纲（耦合系数）
  double couple_coe_1_2;
  /// 无量纲（耦合系数）
  double couple_coe_2_3;
  /// 无量纲（耦合系数）
  double couple_coe_3_2;
  /// 无量纲（耦合系数）
  double couple_coe_3_4;
  /// 无量纲（耦合系数）
  double couple_coe_4_5;
  /// 无量纲（耦合系数）
  double couple_coe_4_6;
  /// 无量纲（耦合系数）
  double couple_coe_5_6;
  /// 动态限位上限（SDK 头未标注单位）
  double dynamic_limit_max;
  /// 动态限位下限（SDK 头未标注单位）
  double dynamic_limit_min;
  /// 单位: mm（螺距）
  double pitch;
  /// 单位: mm（滑动电动缸导程，酒槽机型用）
  double sliding_lead_value;
  /// 单位: mm（顶升电动缸导程，酒槽机型用）
  double uplift_lead_value;
  /// 单位: mm（喷料距离，酒槽机型用）
  double spray_distance;
  /// 3轴方向（SDK 头未标注单位）
  double three_axis_direction;
  /// 五轴方向（SDK 头未标注单位）
  double five_axis_direction;
  /// 无量纲（转换比）
  double two_axis_convertion_ratio;
  /// 无量纲（转换比）
  double three_axis_convertion_ratio;
  /// 无量纲（放大比）
  double amplification_ratio;
  /// 无量纲（转换比）
  double convertion_ratio_x;
  /// 无量纲（转换比）
  double convertion_ratio_y;
  /// 无量纲（转换比）
  double convertion_ratio_z;
  /// 无量纲（转换比，五轴混动）
  double convertion_ratio_j1;
  /// 无量纲（转换比，五轴混动）
  double convertion_ratio_j2;
  /// 无量纲（转换比，五轴混动）
  double convertion_ratio_j3;
  /// 无量纲（是否倒装：0/1）
  int32_t upside_down;
  /// 汉禹(HanYu)机型参数 PC（SDK 头未标注单位）
  double pc;
  /// 汉禹机型 SP 点 X,Y,Z（长度 3），单位: mm
  rosidl_runtime_c__double__Sequence sp;
  /// 汉禹机型 TL 点 X,Y,Z（长度 3），单位: mm
  rosidl_runtime_c__double__Sequence tl;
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
