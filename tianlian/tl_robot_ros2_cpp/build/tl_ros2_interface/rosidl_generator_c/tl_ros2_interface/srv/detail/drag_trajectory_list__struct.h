// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/DragTrajectoryList.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_LIST__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_LIST__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/DragTrajectoryList in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__DragTrajectoryList_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__DragTrajectoryList_Request;

// Struct for a sequence of tl_ros2_interface__srv__DragTrajectoryList_Request.
typedef struct tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence
{
  tl_ros2_interface__srv__DragTrajectoryList_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__DragTrajectoryList_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// Member 'trajectory_files'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/DragTrajectoryList in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__DragTrajectoryList_Response
{
  bool success;
  rosidl_runtime_c__String message;
  /// 轨迹文件名列表；查询成功但控制器无轨迹时为空数组
  rosidl_runtime_c__String__Sequence trajectory_files;
} tl_ros2_interface__srv__DragTrajectoryList_Response;

// Struct for a sequence of tl_ros2_interface__srv__DragTrajectoryList_Response.
typedef struct tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence
{
  tl_ros2_interface__srv__DragTrajectoryList_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__DragTrajectoryList_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__DRAG_TRAJECTORY_LIST__STRUCT_H_
