// generated from rosidl_generator_c/resource/idl__functions.h.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__FUNCTIONS_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__FUNCTIONS_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stdlib.h>

#include "rosidl_runtime_c/visibility_control.h"
#include "tl_ros2_interface/msg/rosidl_generator_c__visibility_control.h"

#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.h"

/// Initialize msg/RobotDHParam message.
/**
 * If the init function is called twice for the same message without
 * calling fini inbetween previously allocated memory will be leaked.
 * \param[in,out] msg The previously allocated message pointer.
 * Fields without a default value will not be initialized by this function.
 * You might want to call memset(msg, 0, sizeof(
 * tl_ros2_interface__msg__RobotDHParam
 * )) before or use
 * tl_ros2_interface__msg__RobotDHParam__create()
 * to allocate and initialize the message.
 * \return true if initialization was successful, otherwise false
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__RobotDHParam__init(tl_ros2_interface__msg__RobotDHParam * msg);

/// Finalize msg/RobotDHParam message.
/**
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__RobotDHParam__fini(tl_ros2_interface__msg__RobotDHParam * msg);

/// Create msg/RobotDHParam message.
/**
 * It allocates the memory for the message, sets the memory to zero, and
 * calls
 * tl_ros2_interface__msg__RobotDHParam__init().
 * \return The pointer to the initialized message if successful,
 * otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__msg__RobotDHParam *
tl_ros2_interface__msg__RobotDHParam__create();

/// Destroy msg/RobotDHParam message.
/**
 * It calls
 * tl_ros2_interface__msg__RobotDHParam__fini()
 * and frees the memory of the message.
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__RobotDHParam__destroy(tl_ros2_interface__msg__RobotDHParam * msg);

/// Check for msg/RobotDHParam message equality.
/**
 * \param[in] lhs The message on the left hand size of the equality operator.
 * \param[in] rhs The message on the right hand size of the equality operator.
 * \return true if messages are equal, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__RobotDHParam__are_equal(const tl_ros2_interface__msg__RobotDHParam * lhs, const tl_ros2_interface__msg__RobotDHParam * rhs);

/// Copy a msg/RobotDHParam message.
/**
 * This functions performs a deep copy, as opposed to the shallow copy that
 * plain assignment yields.
 *
 * \param[in] input The source message pointer.
 * \param[out] output The target message pointer, which must
 *   have been initialized before calling this function.
 * \return true if successful, or false if either pointer is null
 *   or memory allocation fails.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__RobotDHParam__copy(
  const tl_ros2_interface__msg__RobotDHParam * input,
  tl_ros2_interface__msg__RobotDHParam * output);

/// Initialize array of msg/RobotDHParam messages.
/**
 * It allocates the memory for the number of elements and calls
 * tl_ros2_interface__msg__RobotDHParam__init()
 * for each element of the array.
 * \param[in,out] array The allocated array pointer.
 * \param[in] size The size / capacity of the array.
 * \return true if initialization was successful, otherwise false
 * If the array pointer is valid and the size is zero it is guaranteed
 # to return true.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__RobotDHParam__Sequence__init(tl_ros2_interface__msg__RobotDHParam__Sequence * array, size_t size);

/// Finalize array of msg/RobotDHParam messages.
/**
 * It calls
 * tl_ros2_interface__msg__RobotDHParam__fini()
 * for each element of the array and frees the memory for the number of
 * elements.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__RobotDHParam__Sequence__fini(tl_ros2_interface__msg__RobotDHParam__Sequence * array);

/// Create array of msg/RobotDHParam messages.
/**
 * It allocates the memory for the array and calls
 * tl_ros2_interface__msg__RobotDHParam__Sequence__init().
 * \param[in] size The size / capacity of the array.
 * \return The pointer to the initialized array if successful, otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__msg__RobotDHParam__Sequence *
tl_ros2_interface__msg__RobotDHParam__Sequence__create(size_t size);

/// Destroy array of msg/RobotDHParam messages.
/**
 * It calls
 * tl_ros2_interface__msg__RobotDHParam__Sequence__fini()
 * on the array,
 * and frees the memory of the array.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__RobotDHParam__Sequence__destroy(tl_ros2_interface__msg__RobotDHParam__Sequence * array);

/// Check for msg/RobotDHParam message array equality.
/**
 * \param[in] lhs The message array on the left hand size of the equality operator.
 * \param[in] rhs The message array on the right hand size of the equality operator.
 * \return true if message arrays are equal in size and content, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__RobotDHParam__Sequence__are_equal(const tl_ros2_interface__msg__RobotDHParam__Sequence * lhs, const tl_ros2_interface__msg__RobotDHParam__Sequence * rhs);

/// Copy an array of msg/RobotDHParam messages.
/**
 * This functions performs a deep copy, as opposed to the shallow copy that
 * plain assignment yields.
 *
 * \param[in] input The source array pointer.
 * \param[out] output The target array pointer, which must
 *   have been initialized before calling this function.
 * \return true if successful, or false if either pointer
 *   is null or memory allocation fails.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__RobotDHParam__Sequence__copy(
  const tl_ros2_interface__msg__RobotDHParam__Sequence * input,
  tl_ros2_interface__msg__RobotDHParam__Sequence * output);

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__FUNCTIONS_H_
