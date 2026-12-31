// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/DragTrajectoryPlayback.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_PLAYBACK__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_PLAYBACK__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'trajectory_name'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/DragTrajectoryPlayback in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__DragTrajectoryPlayback_Request
{
  /// 控制器内轨迹文件名，如 "traj_test.txt"
  rosidl_runtime_c__String trajectory_name;
  /// 回放速度百分比，范围 [1, 100]
  int32_t velocity;
} tl_ros2_interface__srv__DragTrajectoryPlayback_Request;

// Struct for a sequence of tl_ros2_interface__srv__DragTrajectoryPlayback_Request.
typedef struct tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence
{
  tl_ros2_interface__srv__DragTrajectoryPlayback_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in srv/DragTrajectoryPlayback in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__DragTrajectoryPlayback_Response
{
  /// true = 指令已被控制器接受（不代表回放结束）
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__DragTrajectoryPlayback_Response;

// Struct for a sequence of tl_ros2_interface__srv__DragTrajectoryPlayback_Response.
typedef struct tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence
{
  tl_ros2_interface__srv__DragTrajectoryPlayback_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_PLAYBACK__STRUCT_H_
