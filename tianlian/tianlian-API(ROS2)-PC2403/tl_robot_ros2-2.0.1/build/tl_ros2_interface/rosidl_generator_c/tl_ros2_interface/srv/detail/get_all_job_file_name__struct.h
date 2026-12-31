// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/GetAllJobFileName.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_ALL_JOB_FILE_NAME__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_ALL_JOB_FILE_NAME__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

/// Struct defined in srv/GetAllJobFileName in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetAllJobFileName_Request
{
  uint8_t structure_needs_at_least_one_member;
} tl_ros2_interface__srv__GetAllJobFileName_Request;

// Struct for a sequence of tl_ros2_interface__srv__GetAllJobFileName_Request.
typedef struct tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence
{
  tl_ros2_interface__srv__GetAllJobFileName_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetAllJobFileName_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
#include "rosidl_runtime_c/string.h"
// Member 'robots_file'
#include "tl_ros2_interface/msg/detail/job_file_name__struct.h"

/// Struct defined in srv/GetAllJobFileName in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__GetAllJobFileName_Response
{
  bool success;
  rosidl_runtime_c__String message;
  tl_ros2_interface__msg__JobFileName__Sequence robots_file;
} tl_ros2_interface__srv__GetAllJobFileName_Response;

// Struct for a sequence of tl_ros2_interface__srv__GetAllJobFileName_Response.
typedef struct tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence
{
  tl_ros2_interface__srv__GetAllJobFileName_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__GetAllJobFileName_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_ALL_JOB_FILE_NAME__STRUCT_H_
