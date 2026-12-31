// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ModbusMasterParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'type'
#include "rosidl_runtime_c/string.h"
// Member 'tcp'
#include "tl_ros2_interface/msg/detail/modbus_tcp_param__struct.h"
// Member 'rtu'
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__struct.h"

/// Struct defined in msg/ModbusMasterParam in the package tl_ros2_interface.
/**
  * Modbus Master参数
  * 用途：仅作 srv 嵌套参数（ModbusRead / ModbusWrite 请求的 master_param），不发布话题。
 */
typedef struct tl_ros2_interface__msg__ModbusMasterParam
{
  /// 通讯类型："TCP" 或 "RTU"（大小写不敏感）
  rosidl_runtime_c__String type;
  /// 起始地址标志（对应 SDK startAddress）
  bool start_addr;
  /// type="TCP" 时生效
  tl_ros2_interface__msg__ModbusTCPParam tcp;
  /// type="RTU" 时生效
  tl_ros2_interface__msg__ModbusRTUParam rtu;
} tl_ros2_interface__msg__ModbusMasterParam;

// Struct for a sequence of tl_ros2_interface__msg__ModbusMasterParam.
typedef struct tl_ros2_interface__msg__ModbusMasterParam__Sequence
{
  tl_ros2_interface__msg__ModbusMasterParam * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ModbusMasterParam__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MODBUS_MASTER_PARAM__STRUCT_H_
