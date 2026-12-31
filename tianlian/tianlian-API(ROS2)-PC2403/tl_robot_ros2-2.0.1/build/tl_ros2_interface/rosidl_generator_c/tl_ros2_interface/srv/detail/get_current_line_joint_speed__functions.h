// generated from rosidl_generator_c/resource/idl__functions.h.em
// with input from tl_ros2_interface:srv/GetCurrentLineJointSpeed.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__FUNCTIONS_H_
#define TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__FUNCTIONS_H_

#ifdef __cplusplus
extern "C"
{
#endif

#include <stdbool.h>
#include <stdlib.h>

#include "rosidl_runtime_c/visibility_control.h"
#include "tl_ros2_interface/msg/rosidl_generator_c__visibility_control.h"

#include "tl_ros2_interface/srv/detail/get_current_line_joint_speed__struct.h"

/// Initialize srv/GetCurrentLineJointSpeed message.
/**
 * If the init function is called twice for the same message without
 * calling fini inbetween previously allocated memory will be leaked.
 * \param[in,out] msg The previously allocated message pointer.
 * Fields without a default value will not be initialized by this function.
 * You might want to call memset(msg, 0, sizeof(
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request
 * )) before or use
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__create()
 * to allocate and initialize the message.
 * \return true if initialization was successful, otherwise false
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__init(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * msg);

/// Finalize srv/GetCurrentLineJointSpeed message.
/**
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__fini(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * msg);

/// Create srv/GetCurrentLineJointSpeed message.
/**
 * It allocates the memory for the message, sets the memory to zero, and
 * calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__init().
 * \return The pointer to the initialized message if successful,
 * otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request *
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__create();

/// Destroy srv/GetCurrentLineJointSpeed message.
/**
 * It calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__fini()
 * and frees the memory of the message.
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__destroy(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * msg);

/// Check for srv/GetCurrentLineJointSpeed message equality.
/**
 * \param[in] lhs The message on the left hand size of the equality operator.
 * \param[in] rhs The message on the right hand size of the equality operator.
 * \return true if messages are equal, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__are_equal(const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * lhs, const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * rhs);

/// Copy a srv/GetCurrentLineJointSpeed message.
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
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__copy(
  const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * input,
  tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request * output);

/// Initialize array of srv/GetCurrentLineJointSpeed messages.
/**
 * It allocates the memory for the number of elements and calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__init()
 * for each element of the array.
 * \param[in,out] array The allocated array pointer.
 * \param[in] size The size / capacity of the array.
 * \return true if initialization was successful, otherwise false
 * If the array pointer is valid and the size is zero it is guaranteed
 # to return true.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__init(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * array, size_t size);

/// Finalize array of srv/GetCurrentLineJointSpeed messages.
/**
 * It calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__fini()
 * for each element of the array and frees the memory for the number of
 * elements.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__fini(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * array);

/// Create array of srv/GetCurrentLineJointSpeed messages.
/**
 * It allocates the memory for the array and calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__init().
 * \param[in] size The size / capacity of the array.
 * \return The pointer to the initialized array if successful, otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence *
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__create(size_t size);

/// Destroy array of srv/GetCurrentLineJointSpeed messages.
/**
 * It calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__fini()
 * on the array,
 * and frees the memory of the array.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__destroy(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * array);

/// Check for srv/GetCurrentLineJointSpeed message array equality.
/**
 * \param[in] lhs The message array on the left hand size of the equality operator.
 * \param[in] rhs The message array on the right hand size of the equality operator.
 * \return true if message arrays are equal in size and content, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__are_equal(const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * lhs, const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * rhs);

/// Copy an array of srv/GetCurrentLineJointSpeed messages.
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
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence__copy(
  const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * input,
  tl_ros2_interface__srv__GetCurrentLineJointSpeed_Request__Sequence * output);

/// Initialize srv/GetCurrentLineJointSpeed message.
/**
 * If the init function is called twice for the same message without
 * calling fini inbetween previously allocated memory will be leaked.
 * \param[in,out] msg The previously allocated message pointer.
 * Fields without a default value will not be initialized by this function.
 * You might want to call memset(msg, 0, sizeof(
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response
 * )) before or use
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__create()
 * to allocate and initialize the message.
 * \return true if initialization was successful, otherwise false
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__init(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * msg);

/// Finalize srv/GetCurrentLineJointSpeed message.
/**
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__fini(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * msg);

/// Create srv/GetCurrentLineJointSpeed message.
/**
 * It allocates the memory for the message, sets the memory to zero, and
 * calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__init().
 * \return The pointer to the initialized message if successful,
 * otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response *
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__create();

/// Destroy srv/GetCurrentLineJointSpeed message.
/**
 * It calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__fini()
 * and frees the memory of the message.
 * \param[in,out] msg The allocated message pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__destroy(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * msg);

/// Check for srv/GetCurrentLineJointSpeed message equality.
/**
 * \param[in] lhs The message on the left hand size of the equality operator.
 * \param[in] rhs The message on the right hand size of the equality operator.
 * \return true if messages are equal, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__are_equal(const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * lhs, const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * rhs);

/// Copy a srv/GetCurrentLineJointSpeed message.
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
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__copy(
  const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * input,
  tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response * output);

/// Initialize array of srv/GetCurrentLineJointSpeed messages.
/**
 * It allocates the memory for the number of elements and calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__init()
 * for each element of the array.
 * \param[in,out] array The allocated array pointer.
 * \param[in] size The size / capacity of the array.
 * \return true if initialization was successful, otherwise false
 * If the array pointer is valid and the size is zero it is guaranteed
 # to return true.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__init(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * array, size_t size);

/// Finalize array of srv/GetCurrentLineJointSpeed messages.
/**
 * It calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__fini()
 * for each element of the array and frees the memory for the number of
 * elements.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__fini(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * array);

/// Create array of srv/GetCurrentLineJointSpeed messages.
/**
 * It allocates the memory for the array and calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__init().
 * \param[in] size The size / capacity of the array.
 * \return The pointer to the initialized array if successful, otherwise NULL
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence *
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__create(size_t size);

/// Destroy array of srv/GetCurrentLineJointSpeed messages.
/**
 * It calls
 * tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__fini()
 * on the array,
 * and frees the memory of the array.
 * \param[in,out] array The initialized array pointer.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
void
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__destroy(tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * array);

/// Check for srv/GetCurrentLineJointSpeed message array equality.
/**
 * \param[in] lhs The message array on the left hand size of the equality operator.
 * \param[in] rhs The message array on the right hand size of the equality operator.
 * \return true if message arrays are equal in size and content, otherwise false.
 */
ROSIDL_GENERATOR_C_PUBLIC_tl_ros2_interface
bool
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__are_equal(const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * lhs, const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * rhs);

/// Copy an array of srv/GetCurrentLineJointSpeed messages.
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
tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence__copy(
  const tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * input,
  tl_ros2_interface__srv__GetCurrentLineJointSpeed_Response__Sequence * output);

#ifdef __cplusplus
}
#endif

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__GET_CURRENT_LINE_JOINT_SPEED__FUNCTIONS_H_
