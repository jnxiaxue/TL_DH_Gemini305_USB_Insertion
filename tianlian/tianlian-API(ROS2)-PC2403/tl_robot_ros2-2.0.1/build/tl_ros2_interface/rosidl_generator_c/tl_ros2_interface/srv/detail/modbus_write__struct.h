// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/ModbusWrite.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_WRITE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_WRITE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'data'
#include "rosidl_runtime_c/primitives_sequence.h"
// Member 'master_param'
#include "tl_ros2_interface/msg/detail/modbus_master_param__struct.h"

/// Struct defined in srv/ModbusWrite in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__ModbusWrite_Request
{
  int32_t master_id;
  int32_t addr;
  rosidl_runtime_c__int32__Sequence data;
  tl_ros2_interface__msg__ModbusMasterParam master_param;
} tl_ros2_interface__srv__ModbusWrite_Request;

// Struct for a sequence of tl_ros2_interface__srv__ModbusWrite_Request.
typedef struct tl_ros2_interface__srv__ModbusWrite_Request__Sequence
{
  tl_ros2_interface__srv__ModbusWrite_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__ModbusWrite_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/ModbusWrite in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__ModbusWrite_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__ModbusWrite_Response;

// Struct for a sequence of tl_ros2_interface__srv__ModbusWrite_Response.
typedef struct tl_ros2_interface__srv__ModbusWrite_Response__Sequence
{
  tl_ros2_interface__srv__ModbusWrite_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__ModbusWrite_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__MODBUS_WRITE__STRUCT_H_
