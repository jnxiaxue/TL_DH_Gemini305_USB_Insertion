// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetRobotJointParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetRobotJointParam in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetRobotJointParam_Request
{
  /// 关节轴序号（从 1 开始）
  int32_t id;
} tl_ros2_interface__srv__GetRobotJointParam_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetRobotJointParam_Request.
typedef struct tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence
{
  tl_ros2_interface__srv__GetRobotJointParam_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetRobotJointParam_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'param'
#include "tl_ros2_interface/msg/detail/robot_joint_param__struct.h"

/// Struct defined in srv/GetRobotJointParam in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetRobotJointParam_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 关节参数（单位见 RobotJointParam.msg）
  tl_ros2_interface__msg__RobotJointParam param;
} tl_ros2_interface__srv__GetRobotJointParam_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetRobotJointParam_Response.
typedef struct tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence
{
  tl_ros2_interface__srv__GetRobotJointParam_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetRobotJointParam_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_JOINT_PARAM__STRUCT_H_
