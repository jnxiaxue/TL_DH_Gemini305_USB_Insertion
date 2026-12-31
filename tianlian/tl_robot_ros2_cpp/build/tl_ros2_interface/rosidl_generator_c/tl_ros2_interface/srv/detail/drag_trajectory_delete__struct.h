// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/DragTrajectoryDelete.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_DELETE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_DELETE__STRUCT_H_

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

/// Struct defined in srv/DragTrajectoryDelete in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__DragTrajectoryDelete_Request
{
  /// 控制器内轨迹文件名，如 "traj_test.txt"
  rosidl_runtime_c__String trajectory_name;
} tl_ros2_interface__srv__DragTrajectoryDelete_Request;

// Struct for a sequence of tl_ros2_interface__srv__DragTrajectoryDelete_Request.
typedef struct tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence
{
  tl_ros2_interface__srv__DragTrajectoryDelete_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__DragTrajectoryDelete_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in srv/DragTrajectoryDelete in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__DragTrajectoryDelete_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__DragTrajectoryDelete_Response;

// Struct for a sequence of tl_ros2_interface__srv__DragTrajectoryDelete_Response.
typedef struct tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence
{
  tl_ros2_interface__srv__DragTrajectoryDelete_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__DragTrajectoryDelete_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_DELETE__STRUCT_H_
