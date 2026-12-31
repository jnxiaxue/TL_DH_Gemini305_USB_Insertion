// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetJointVoltage.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetJointVoltage in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetJointVoltage_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetJointVoltage_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetJointVoltage_Request.
typedef struct tl_ros2_interface__srv__GetJointVoltage_Request__Sequence
{
  tl_ros2_interface__srv__GetJointVoltage_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetJointVoltage_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'joint_voltage'
// Member 'positioner_voltage'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/GetJointVoltage in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetJointVoltage_Response
{
  bool success;
  rosidl_runtime_c__String message;
  rosidl_runtime_c__double__Sequence joint_voltage;
  rosidl_runtime_c__double__Sequence positioner_voltage;
} tl_ros2_interface__srv__GetJointVoltage_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetJointVoltage_Response.
typedef struct tl_ros2_interface__srv__GetJointVoltage_Response__Sequence
{
  tl_ros2_interface__srv__GetJointVoltage_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetJointVoltage_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_JOINT_VOLTAGE__STRUCT_H_
