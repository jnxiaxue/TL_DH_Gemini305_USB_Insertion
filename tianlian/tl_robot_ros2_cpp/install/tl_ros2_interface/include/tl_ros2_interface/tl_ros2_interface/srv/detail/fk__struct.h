// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/Fk.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__FK__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__FK__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'joints'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/Fk in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__Fk_Request
{
  /// 输出位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
  int32_t frame;
  /// 关节角，6 或 7 元素（不少于本体轴数，rad；6 轴第 7 位为外部轴，本地模型忽略）
  rosidl_runtime_c__double__Sequence joints;
} tl_ros2_interface__srv__Fk_Request;

// Struct for a sequence of tl_ros2_interface__srv__Fk_Request.
typedef struct tl_ros2_interface__srv__Fk_Request__Sequence
{
  tl_ros2_interface__srv__Fk_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__Fk_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'pose'
#include "tl_ros2_interface/msg/detail/cartesian_pose__struct.h"

/// Struct defined in srv/Fk in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__Fk_Response
{
  /// 0=OK；-1=参数/模型非法；-2=未连接
  int32_t status;
  /// 成功/失败描述
  rosidl_runtime_c__String message;
  /// TCP 位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，6 轴为 0，7 轴 ψ 无定义时为 NaN）
  tl_ros2_interface__msg__CartesianPose pose;
} tl_ros2_interface__srv__Fk_Response;

// Struct for a sequence of tl_ros2_interface__srv__Fk_Response.
typedef struct tl_ros2_interface__srv__Fk_Response__Sequence
{
  tl_ros2_interface__srv__Fk_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__Fk_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__FK__STRUCT_H_
