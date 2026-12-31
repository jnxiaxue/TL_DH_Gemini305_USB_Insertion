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
 */
typedef struct tl_ros2_interface__msg__ModbusRTUParam
{
  int32_t slave_id;
  int32_t port;
  int32_t baudrate;
  int32_t data_bit;
  int32_t stop_bit;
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
