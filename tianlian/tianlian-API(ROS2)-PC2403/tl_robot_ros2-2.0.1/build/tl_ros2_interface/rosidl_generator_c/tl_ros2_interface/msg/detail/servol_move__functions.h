// generated from rosidl_generator_c/resource/idl__functions.h.em
// with input from tl_ros2_interface:msg/ServolMove.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__FUNCTIONS_H_
#define TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__FUNCTIONS_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stdlib.h>

#include "rosidl_runtime_c/visibility_control.h"
#include "tl_ros2_interface/msg/rosidl_generator_c__visibility_control.h"

#include "tl_ros2_interface/msg/detail/servol_move__struct.h"

/// Initialize msg/ServolMove message.
/**
 * If the init function is called twice for the same message without
 * calling fini inbetween previously allocated memory will be leaked.
 * \param[in,out] msg The previously allocated message pointer.
 * Fields without a default value will not be initialized by this function.
 * You might want to call memset(msg, 0, sizeof(
 * tl_ros2_interface__msg__ServolMove
 * )) before or use
 * tl_ros2_interface__msg__ServolMove__create()
 * to allocate and initialize the message.
 * \return true if initialization was successful, otherwise false
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__ServolMove__init(tl_ros2_interface__msg__ServolMove * msg);

/// Finalize msg/ServolMove message.
/**
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__ServolMove__fini(tl_ros2_interface__msg__ServolMove * msg);

/// Create msg/ServolMove message.
/**
 * It allocates the memory for the message, sets the memory to zero, and
 * calls
 * tl_ros2_interface__msg__ServolMove__init().
 * \return The pointer to the initialized message if successful,
 * otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__msg__ServolMove *
tl_ros2_interface__msg__ServolMove__create();

/// Destroy msg/ServolMove message.
/**
 * It calls
 * tl_ros2_interface__msg__ServolMove__fini()
 * and frees the memory of the message.
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__ServolMove__destroy(tl_ros2_interface__msg__ServolMove * msg);

/// Check for msg/ServolMove message equality.
/**
 * \param[in] lhs The message on the left hand size of the equality operator.
 * \param[in] rhs The message on the right hand size of the equality operator.
 * \return true if messages are equal, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__ServolMove__are_equal(const tl_ros2_interface__msg__ServolMove * lhs, const tl_ros2_interface__msg__ServolMove * rhs);

/// Copy a msg/ServolMove message.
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
tl_ros2_interface__msg__ServolMove__copy(
  const tl_ros2_interface__msg__ServolMove * input,
  tl_ros2_interface__msg__ServolMove * output);

/// Initialize array of msg/ServolMove messages.
/**
 * It allocates the memory for the number of elements and calls
 * tl_ros2_interface__msg__ServolMove__init()
 * for each element of the array.
 * \param[in,out] array The allocated array pointer.
 * \param[in] size The size / capacity of the array.
 * \return true if initialization was successful, otherwise false
 * If the array pointer is valid and the size is zero it is guaranteed
 # to return true.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__ServolMove__Sequence__init(tl_ros2_interface__msg__ServolMove__Sequence * array, size_t size);

/// Finalize array of msg/ServolMove messages.
/**
 * It calls
 * tl_ros2_interface__msg__ServolMove__fini()
 * for each element of the array and frees the memory for the number of
 * elements.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__ServolMove__Sequence__fini(tl_ros2_interface__msg__ServolMove__Sequence * array);

/// Create array of msg/ServolMove messages.
/**
 * It allocates the memory for the array and calls
 * tl_ros2_interface__msg__ServolMove__Sequence__init().
 * \param[in] size The size / capacity of the array.
 * \return The pointer to the initialized array if successful, otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__msg__ServolMove__Sequence *
tl_ros2_interface__msg__ServolMove__Sequence__create(size_t size);

/// Destroy array of msg/ServolMove messages.
/**
 * It calls
 * tl_ros2_interface__msg__ServolMove__Sequence__fini()
 * on the array,
 * and frees the memory of the array.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__msg__ServolMove__Sequence__destroy(tl_ros2_interface__msg__ServolMove__Sequence * array);

/// Check for msg/ServolMove message array equality.
/**
 * \param[in] lhs The message array on the left hand size of the equality operator.
 * \param[in] rhs The message array on the right hand size of the equality operator.
 * \return true if message arrays are equal in size and content, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__msg__ServolMove__Sequence__are_equal(const tl_ros2_interface__msg__ServolMove__Sequence * lhs, const tl_ros2_interface__msg__ServolMove__Sequence * rhs);

/// Copy an array of msg/ServolMove messages.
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
tl_ros2_interface__msg__ServolMove__Sequence__copy(
  const tl_ros2_interface__msg__ServolMove__Sequence * input,
  tl_ros2_interface__msg__ServolMove__Sequence * output);

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__SERVOL_MOVE__FUNCTIONS_H_
