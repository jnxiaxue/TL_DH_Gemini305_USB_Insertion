// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:action/Move.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__ACTION__DETAIL__MOVE__STRUCT_H_
#define TL_ROS2_INTERFACE__ACTION__DETAIL__MOVE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'command'
#include "tl_ros2_interface/msg/detail/move_command__struct.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_Goal
{
  /// Goal
  /// 运动指令；target_pos_value 必须为 14 维
  tl_ros2_interface__msg__MoveCommand command;
  /// 超时秒数；<=0 时使用节点参数 motion_action_timeout
  double timeout_sec;
} tl_ros2_interface__action__Move_Goal;

// Struct for a sequence of tl_ros2_interface__action__Move_Goal.
typedef struct tl_ros2_interface__action__Move_Goal__Sequence
{
  tl_ros2_interface__action__Move_Goal * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_Goal__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_Result
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__action__Move_Result;

// Struct for a sequence of tl_ros2_interface__action__Move_Result.
typedef struct tl_ros2_interface__action__Move_Result__Sequence
{
  tl_ros2_interface__action__Move_Result * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_Result__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'current_pose'
#include "tl_ros2_interface/msg/detail/cartesian_pose__struct.h"
// Member 'state'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_Feedback
{
  /// 0.0–1.0；-1 表示当前坐标系无法计算
  double progress;
  /// 来自 MCS 状态流；无流时为零值
  tl_ros2_interface__msg__CartesianPose current_pose;
  /// RUNNING / STOP / PAUSE
  rosidl_runtime_c__String state;
} tl_ros2_interface__action__Move_Feedback;

// Struct for a sequence of tl_ros2_interface__action__Move_Feedback.
typedef struct tl_ros2_interface__action__Move_Feedback__Sequence
{
  tl_ros2_interface__action__Move_Feedback * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_Feedback__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
#include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'goal'
#include "tl_ros2_interface/action/detail/move__struct.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_SendGoal_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
  tl_ros2_interface__action__Move_Goal goal;
} tl_ros2_interface__action__Move_SendGoal_Request;

// Struct for a sequence of tl_ros2_interface__action__Move_SendGoal_Request.
typedef struct tl_ros2_interface__action__Move_SendGoal_Request__Sequence
{
  tl_ros2_interface__action__Move_SendGoal_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_SendGoal_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'stamp'
#include "builtin_interfaces/msg/detail/time__struct.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_SendGoal_Response
{
  bool accepted;
  builtin_interfaces__msg__Time stamp;
} tl_ros2_interface__action__Move_SendGoal_Response;

// Struct for a sequence of tl_ros2_interface__action__Move_SendGoal_Response.
typedef struct tl_ros2_interface__action__Move_SendGoal_Response__Sequence
{
  tl_ros2_interface__action__Move_SendGoal_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_SendGoal_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_GetResult_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
} tl_ros2_interface__action__Move_GetResult_Request;

// Struct for a sequence of tl_ros2_interface__action__Move_GetResult_Request.
typedef struct tl_ros2_interface__action__Move_GetResult_Request__Sequence
{
  tl_ros2_interface__action__Move_GetResult_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_GetResult_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'result'
// already included above
// #include "tl_ros2_interface/action/detail/move__struct.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_GetResult_Response
{
  int8_t status;
  tl_ros2_interface__action__Move_Result result;
} tl_ros2_interface__action__Move_GetResult_Response;

// Struct for a sequence of tl_ros2_interface__action__Move_GetResult_Response.
typedef struct tl_ros2_interface__action__Move_GetResult_Response__Sequence
{
  tl_ros2_interface__action__Move_GetResult_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_GetResult_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'feedback'
// already included above
// #include "tl_ros2_interface/action/detail/move__struct.h"

/// Struct defined in action/Move in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__Move_FeedbackMessage
{
  unique_identifier_msgs__msg__UUID goal_id;
  tl_ros2_interface__action__Move_Feedback feedback;
} tl_ros2_interface__action__Move_FeedbackMessage;

// Struct for a sequence of tl_ros2_interface__action__Move_FeedbackMessage.
typedef struct tl_ros2_interface__action__Move_FeedbackMessage__Sequence
{
  tl_ros2_interface__action__Move_FeedbackMessage * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__Move_FeedbackMessage__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__ACTION__DETAIL__MOVE__STRUCT_H_
