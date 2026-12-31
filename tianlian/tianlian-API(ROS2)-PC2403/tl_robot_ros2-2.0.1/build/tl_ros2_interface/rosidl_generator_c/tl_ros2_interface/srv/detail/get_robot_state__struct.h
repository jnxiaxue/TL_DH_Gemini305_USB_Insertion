// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetRobotState.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'io_port'
// Member 'optional'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/GetRobotState in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetRobotState_Request
{
  int32_t channel;
  bool stop;
  int32_t mode;
  int32_t interval;
  bool io_state;
  int32_t position;
  bool detail_motion_pos;
  int32_t pos_sum;
  rosidl_runtime_c__String__Sequence io_port;
  rosidl_runtime_c__String__Sequence optional;
} tl_ros2_interface__srv__GetRobotState_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetRobotState_Request.
typedef struct tl_ros2_interface__srv__GetRobotState_Request__Sequence
{
  tl_ros2_interface__srv__GetRobotState_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetRobotState_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in srv/GetRobotState in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetRobotState_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__GetRobotState_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetRobotState_Response.
typedef struct tl_ros2_interface__srv__GetRobotState_Response__Sequence
{
  tl_ros2_interface__srv__GetRobotState_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetRobotState_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ROBOT_STATE__STRUCT_H_
