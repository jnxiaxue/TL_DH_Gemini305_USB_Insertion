// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ModbusRTUParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'check_bit'
#include "rosidl_runtime_c/string.h"

/// Struct defined in msg/ModbusRTUParam in the package tl_ros2_interface.
/**
  * Modbus RTU参数
  * 用途：仅作 srv 嵌套参数（经 ModbusMasterParam 用于 ModbusRead / ModbusWrite），不发布话题。
 */
typedef struct tl_ros2_interface__msg__ModbusRTUParam
{
  /// 从站 ID
  int32_t slave_id;
  /// 串口号
  int32_t port;
  /// 波特率，单位：bit/s
  int32_t baudrate;
  /// 数据位
  int32_t data_bit;
  /// 停止位
  int32_t stop_bit;
  /// 校验方式（字符串，取值由控制器定义）
  rosidl_runtime_c__String check_bit;
} tl_ros2_interface__msg__ModbusRTUParam;

// Struct for a sequence of tl_ros2_interface__msg__ModbusRTUParam.
typedef struct tl_ros2_interface__msg__ModbusRTUParam__Sequence
{
  tl_ros2_interface__msg__ModbusRTUParam * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ModbusRTUParam__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_RTU_PARAM__STRUCT_H_
