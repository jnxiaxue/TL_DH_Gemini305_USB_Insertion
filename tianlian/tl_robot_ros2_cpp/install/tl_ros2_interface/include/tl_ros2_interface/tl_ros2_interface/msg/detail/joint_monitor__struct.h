// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__STRUCT_H_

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

/// Struct defined in msg/JointMonitor in the package tl_ros2_interface.
/**
  * 关节监测（/tl_driver/joint_monitor，默认 2 Hz，joint_monitor_rate 可配，0=关闭）
  * 同一回调内依次查询电流、温度、电压，整帧覆盖，不跨帧复用旧值。
  * 数组定长，元素顺序与关节一致；查询失败或数据不足时缺失元素为 NaN（quiet_NaN）。
  * header.stamp 为本帧查询完成后的采样时刻。
 */
typedef struct tl_ros2_interface__msg__JointMonitor
{
  std_msgs__msg__Header header;
  /// 电机电流，单位：A（SDK 头标 ‰，驱动未换算，沿用现有 ROS 口径）；缺失为 NaN
  double motor_current[7];
  /// 关节温度，单位：°C；缺失为 NaN
  double temperature[7];
  /// 关节电压，单位：V；缺失为 NaN
  double joint_voltage[7];
} tl_ros2_interface__msg__JointMonitor;

// Struct for a sequence of tl_ros2_interface__msg__JointMonitor.
typedef struct tl_ros2_interface__msg__JointMonitor__Sequence
{
  tl_ros2_interface__msg__JointMonitor * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__JointMonitor__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOINT_MONITOR__STRUCT_H_
