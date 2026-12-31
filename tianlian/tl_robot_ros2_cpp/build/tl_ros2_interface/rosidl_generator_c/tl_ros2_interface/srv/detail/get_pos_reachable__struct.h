// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetPosReachable.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'pos'
#include "rosidl_runtime_c/primitives_sequence.h"
// Member 'move_type'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/GetPosReachable in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetPosReachable_Request
{
  /// 长度 14，布局同全局点位：[0]坐标系 [1]单位制 [2]形态 [3]工具 [4]用户 [5][6]备用 [7-13]点位（位置 mm、角度按 [1]）
  rosidl_runtime_c__double__Sequence pos;
  /// 运动类型："MOVJ" 或 "MOVL"
  rosidl_runtime_c__String move_type;
} tl_ros2_interface__srv__GetPosReachable_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetPosReachable_Request.
typedef struct tl_ros2_interface__srv__GetPosReachable_Request__Sequence
{
  tl_ros2_interface__srv__GetPosReachable_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetPosReachable_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in srv/GetPosReachable in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetPosReachable_Response
{
  /// 查询本身是否成功（与可达性解耦）
  bool success;
  /// 成功/失败描述
  rosidl_runtime_c__String message;
  /// success=true 时有效：true=可达，false=不可达
  bool reachable;
} tl_ros2_interface__srv__GetPosReachable_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetPosReachable_Response.
typedef struct tl_ros2_interface__srv__GetPosReachable_Response__Sequence
{
  tl_ros2_interface__srv__GetPosReachable_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetPosReachable_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_POS_REACHABLE__STRUCT_H_
