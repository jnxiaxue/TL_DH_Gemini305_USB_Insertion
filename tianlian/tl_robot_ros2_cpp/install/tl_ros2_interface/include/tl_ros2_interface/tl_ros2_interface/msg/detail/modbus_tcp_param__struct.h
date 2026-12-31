// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ModbusTCPParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'ip'
#include "rosidl_runtime_c/string.h"

/// Struct defined in msg/ModbusTCPParam in the package tl_ros2_interface.
/**
  * Modbus TCP参数
  * 用途：仅作 srv 嵌套参数（经 ModbusMasterParam 用于 ModbusRead / ModbusWrite），不发布话题。
 */
typedef struct tl_ros2_interface__msg__ModbusTCPParam
{
  /// 目标 IP
  rosidl_runtime_c__String ip;
  /// 目标 TCP 端口
  int32_t port;
} tl_ros2_interface__msg__ModbusTCPParam;

// Struct for a sequence of tl_ros2_interface__msg__ModbusTCPParam.
typedef struct tl_ros2_interface__msg__ModbusTCPParam__Sequence
{
  tl_ros2_interface__msg__ModbusTCPParam * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ModbusTCPParam__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_TCP_PARAM__STRUCT_H_
