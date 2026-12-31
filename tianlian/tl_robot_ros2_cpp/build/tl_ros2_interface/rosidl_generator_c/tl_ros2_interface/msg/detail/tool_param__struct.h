// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ToolParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in msg/ToolParam in the package tl_ros2_interface.
/**
  * 工具参数
  * 用途：仅作 srv 嵌套参数（SetToolParam.param），不发布话题。
  * 单位遵循 REP 103：位置 m、旋转 rad、质量 kg；驱动在边界换算到 SDK 的 mm / 度。
 */
typedef struct tl_ros2_interface__msg__ToolParam
{
  /// 末端工具 X 轴向偏移，单位：m
  double x;
  /// 末端工具 Y 轴向偏移，单位：m
  double y;
  /// 末端工具 Z 轴向偏移，单位：m
  double z;
  /// 绕 A 轴旋转，单位：rad
  double a;
  /// 绕 B 轴旋转，单位：rad
  double b;
  /// 绕 C 轴旋转，单位：rad
  double c;
  /// 负载质量，单位：kg
  double payload_mass;
  /// 负载惯量（SDK 未标注单位）
  double payload_inertia;
  /// 负载质心 X，单位：m
  double payload_mass_center_x;
  /// 负载质心 Y，单位：m
  double payload_mass_center_y;
  /// 负载质心 Z，单位：m
  double payload_mass_center_z;
} tl_ros2_interface__msg__ToolParam;

// Struct for a sequence of tl_ros2_interface__msg__ToolParam.
typedef struct tl_ros2_interface__msg__ToolParam__Sequence
{
  tl_ros2_interface__msg__ToolParam * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ToolParam__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__TOOL_PARAM__STRUCT_H_
