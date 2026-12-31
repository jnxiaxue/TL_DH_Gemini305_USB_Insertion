// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:srv/LogDownload.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__STRUCT_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'directory_path'
#include "rosidl_runtime_c/string.h"

/// Struct defined in srv/LogDownload in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__LogDownload_Request
{
  int32_t count;
  rosidl_runtime_c__String directory_path;
} tl_ros2_interface__srv__LogDownload_Request;

// Struct for a sequence of tl_ros2_interface__srv__LogDownload_Request.
typedef struct tl_ros2_interface__srv__LogDownload_Request__Sequence
{
  tl_ros2_interface__srv__LogDownload_Request * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__LogDownload_Request__Sequence;


// Constants defined in the message

// Include directives for member types
// Member 'message'
// already included above
// #include "rosidl_runtime_c/string.h"

/// Struct defined in srv/LogDownload in the package tl_ros2_interface.
typedef struct tl_ros2_interface__srv__LogDownload_Response
{
  bool success;
  rosidl_runtime_c__String message;
} tl_ros2_interface__srv__LogDownload_Response;

// Struct for a sequence of tl_ros2_interface__srv__LogDownload_Response.
typedef struct tl_ros2_interface__srv__LogDownload_Response__Sequence
{
  tl_ros2_interface__srv__LogDownload_Response * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__srv__LogDownload_Response__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__LOG_DOWNLOAD__STRUCT_H_
