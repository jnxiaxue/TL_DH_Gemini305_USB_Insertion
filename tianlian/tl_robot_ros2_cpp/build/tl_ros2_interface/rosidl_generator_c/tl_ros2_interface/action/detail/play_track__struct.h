// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:action/PlayTrack.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__ACTION__DETAIL__PLAY_TRACK__STRUCT_H_
#define TL_ROS2_INTERFACE__ACTION__DETAIL__PLAY_TRACK__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_Goal
{
  /// Goal
  /// 回放速度百分比 1–100
  int32_t vel;
  /// 超时秒数；<=0 时使用节点参数 track_action_timeout
  double timeout_sec;
} tl_ros2_interface__action__PlayTrack_Goal;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_Goal.
typedef struct tl_ros2_interface__action__PlayTrack_Goal__Sequence
{
  tl_ros2_interface__action__PlayTrack_Goal * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_Goal__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_Result
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__action__PlayTrack_Result;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_Result.
typedef struct tl_ros2_interface__action__PlayTrack_Result__Sequence
{
  tl_ros2_interface__action__PlayTrack_Result * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_Result__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'state'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_Feedback
{
  /// 控制器不提供回放进度，固定为 -1
  double progress;
  /// RUNNING / STOP / PAUSE
  rosidl_runtime_c__String state;
} tl_ros2_interface__action__PlayTrack_Feedback;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_Feedback.
typedef struct tl_ros2_interface__action__PlayTrack_Feedback__Sequence
{
  tl_ros2_interface__action__PlayTrack_Feedback * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_Feedback__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
#include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'goal'
#include "tl_ros2_interface/action/detail/play_track__struct.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_SendGoal_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
  tl_ros2_interface__action__PlayTrack_Goal goal;
} tl_ros2_interface__action__PlayTrack_SendGoal_Request;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_SendGoal_Request.
typedef struct tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence
{
  tl_ros2_interface__action__PlayTrack_SendGoal_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_SendGoal_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'stamp'
#include "builtin_interfaces/msg/detail/time__struct.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_SendGoal_Response
{
  bool accepted;
  builtin_interfaces__msg__Time stamp;
} tl_ros2_interface__action__PlayTrack_SendGoal_Response;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_SendGoal_Response.
typedef struct tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence
{
  tl_ros2_interface__action__PlayTrack_SendGoal_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_SendGoal_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_GetResult_Request
{
  unique_identifier_msgs__msg__UUID goal_id;
} tl_ros2_interface__action__PlayTrack_GetResult_Request;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_GetResult_Request.
typedef struct tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence
{
  tl_ros2_interface__action__PlayTrack_GetResult_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_GetResult_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'result'
// already included above
// #include "tl_ros2_interface/action/detail/play_track__struct.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_GetResult_Response
{
  int8_t status;
  tl_ros2_interface__action__PlayTrack_Result result;
} tl_ros2_interface__action__PlayTrack_GetResult_Response;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_GetResult_Response.
typedef struct tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence
{
  tl_ros2_interface__action__PlayTrack_GetResult_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_GetResult_Response__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'goal_id'
// already included above
// #include "unique_identifier_msgs/msg/detail/uuid__struct.h"
// Member 'feedback'
// already included above
// #include "tl_ros2_interface/action/detail/play_track__struct.h"

/// Struct defined in action/PlayTrack in the package tl_ros2_interface.
typedef struct tl_ros2_interface__action__PlayTrack_FeedbackMessage
{
  unique_identifier_msgs__msg__UUID goal_id;
  tl_ros2_interface__action__PlayTrack_Feedback feedback;
} tl_ros2_interface__action__PlayTrack_FeedbackMessage;

// Struct for a sequence of tl_ros2_interface__action__PlayTrack_FeedbackMessage.
typedef struct tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence
{
  tl_ros2_interface__action__PlayTrack_FeedbackMessage * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__action__PlayTrack_FeedbackMessage__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__ACTION__DETAIL__PLAY_TRACK__STRUCT_H_
