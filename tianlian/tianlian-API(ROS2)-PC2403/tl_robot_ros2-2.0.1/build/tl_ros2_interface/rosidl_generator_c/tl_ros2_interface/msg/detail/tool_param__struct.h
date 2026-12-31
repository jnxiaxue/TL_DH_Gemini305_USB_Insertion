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
  * 单位约定：x/y/z 与 payload_mass_center_x/y/z 为 mm；payload_mass 为 kg；payload_inertia 为 kg·m²；
  * a/b/c 见对应行尾说明（SDK 头仅写「绕 A/B/C 轴旋转量」，未标注单位）。
 */
typedef struct tl_ros2_interface__msg__ToolParam
{
  /// 单位: mm（工具 X 轴偏移量）
  double x;
  /// 单位: mm（工具 Y 轴偏移量）
  double y;
  /// 单位: mm（工具 Z 轴偏移量）
  double z;
  /// 绕 A 轴旋转量：现文档标 度，SDK 头未标注（现场核对后再定稿）
  double a;
  /// 绕 B 轴旋转量：现文档标 度，SDK 头未标注（现场核对后再定稿）
  double b;
  /// 绕 C 轴旋转量：现文档标 度，SDK 头未标注（现场核对后再定稿）
  double c;
  /// 单位: kg（负载质量）
  double payload_mass;
  /// 单位: kg·m²（负载惯量）
  double payload_inertia;
  /// 单位: mm（负载质心 X）
  double payload_mass_center_x;
  /// 单位: mm（负载质心 Y）
  double payload_mass_center_y;
  /// 单位: mm（负载质心 Z）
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
