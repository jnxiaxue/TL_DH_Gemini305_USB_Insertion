// NOLINT: This file starts with a BOM since it contain non-ASCII characters
// generated from rosidl_generator_c/resource/idl__struct.h.em
// with input from tl_ros2_interface:msg/ErrorInfo.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__STRUCT_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__STRUCT_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>


// Constants defined in the message

// Include directives for member types
// Member 'header'
#include "std_msgs/msg/detail/header__struct.h"
// Member 'message'
#include "rosidl_runtime_c/string.h"

/// Struct defined in msg/ErrorInfo in the package tl_ros2_interface.
/**
  * 控制器错误/告警（/tl_driver/error_info，事件驱动，不节流）
  * 数据源为控制器 6001 主端口的异步推送（set_receive_error_or_warnning_message_callback）；
  * 每收到一条推送即发布一帧，不在驱动侧做频率限制或去重。
  * message_type / message_code 由控制器原样透传，取值含义见控制器错误码表。
  * header.stamp 为驱动收到推送的时刻；frame_id 留空。
 */
typedef struct tl_ros2_interface__msg__ErrorInfo
{
  std_msgs__msg__Header header;
  /// SDK 回调 messageType
  int32_t message_type;
  /// SDK 回调 messageCode
  int32_t message_code;
  /// SDK 回调 message 文本
  rosidl_runtime_c__String message;
} tl_ros2_interface__msg__ErrorInfo;

// Struct for a sequence of tl_ros2_interface__msg__ErrorInfo.
typedef struct tl_ros2_interface__msg__ErrorInfo__Sequence
{
  tl_ros2_interface__msg__ErrorInfo * data;
  /// The number of valid items in data
  size_t size;
  /// The number of allocated items in data
  size_t capacity;
} tl_ros2_interface__msg__ErrorInfo__Sequence;

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ERROR_INFO__STRUCT_H_
