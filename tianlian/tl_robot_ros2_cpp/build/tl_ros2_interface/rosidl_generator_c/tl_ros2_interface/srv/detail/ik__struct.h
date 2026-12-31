// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/Ik.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__IK__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__IK__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'pose'
#include "tl_ros2_interface/msg/detail/cartesian_pose__struct.h"
// Member 'reference_pos'
#include "rosidl_runtime_c/primitives_sequence.h"

/// Struct defined in srv/Ik in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__Ik_Request
{
  /// 输入位姿坐标系：仅支持 1=基坐标（本地模型不支持工具/用户坐标）
  int32_t frame;
  /// 目标位姿（position m + rpy rad；arm_angle 为冗余臂角 ψ rad，7 轴硬约束，6 轴忽略）
  tl_ros2_interface__msg__CartesianPose pose;
  /// 形态（0=默认/自动；1~8 指定分支）
  int32_t form;
  /// 逆解参考关节角（rad，必填；6 或 7 元素，不少于本体轴数）
  rosidl_runtime_c__double__Sequence reference_pos;
} tl_ros2_interface__srv__Ik_Request;

// Struct for a sequence of tl_ros2_interface__srv__Ik_Request.
typedef struct tl_ros2_interface__srv__Ik_Request__Sequence
{
  tl_ros2_interface__srv__Ik_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__Ik_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/Ik in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__Ik_Response
{
  /// 求解状态：0=OK 1=SINGULAR_WRIST 2=SINGULAR_ELBOW 3=SINGULAR_SHOULDER 4=SINGULAR_ARM_ANGLE 5=BRANCH_SWITCHED（0~5 均成功）；6=UNREACHABLE 7=NO_SOLUTION 8=LIMIT_EXCEEDED 9=NOT_CONVERGED；-1=参数/模型非法 -2=未连接
  int32_t status;
  /// 状态描述（含失败原因）
  rosidl_runtime_c__String message;
  /// 解算关节角（rad，定长 7；失败时为 NaN；6 轴第 7 位为 0）
  double joints[7];
} tl_ros2_interface__srv__Ik_Response;

// Struct for a sequence of tl_ros2_interface__srv__Ik_Response.
typedef struct tl_ros2_interface__srv__Ik_Response__Sequence
{
  tl_ros2_interface__srv__Ik_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__Ik_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__IK__STRUCT_H_
