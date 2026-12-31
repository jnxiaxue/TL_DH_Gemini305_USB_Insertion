// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/QueueMotionMoveJ.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__QUEUE_MOTION_MOVE_J__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__QUEUE_MOTION_MOVE_J__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'cmd'
#include "tl_ros2_interface/msg/detail/move_command__struct.h"

/// Struct defined in srv/QueueMotionMoveJ in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__QueueMotionMoveJ_Request
{
  /// false=新队列立即执行；true=继续排队不运动
  bool is_continue;
  /// 运动指令（单位与布局见 MoveCommand.msg，velocity 同 MOVJ 口径 %）
  tl_ros2_interface__msg__MoveCommand cmd;
} tl_ros2_interface__srv__QueueMotionMoveJ_Request;

// Struct for a sequence of tl_ros2_interface__srv__QueueMotionMoveJ_Request.
typedef struct tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence
{
  tl_ros2_interface__srv__QueueMotionMoveJ_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__QueueMotionMoveJ_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/QueueMotionMoveJ in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__QueueMotionMoveJ_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__QueueMotionMoveJ_Response;

// Struct for a sequence of tl_ros2_interface__srv__QueueMotionMoveJ_Response.
typedef struct tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence
{
  tl_ros2_interface__srv__QueueMotionMoveJ_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__QueueMotionMoveJ_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__QUEUE_MOTION_MOVE_J__STRUCT_H_
