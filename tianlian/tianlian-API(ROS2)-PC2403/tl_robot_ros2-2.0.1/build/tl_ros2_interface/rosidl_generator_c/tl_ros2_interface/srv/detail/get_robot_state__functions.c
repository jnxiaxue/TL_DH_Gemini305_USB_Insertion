// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:srv/GetRobotState.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/srv/detail/get_robot_state__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"

// Include directives for member types
// Member `io_port`
// Member `optional`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__srv__GetRobotState_Request__init(tl_ros2_interface__srv__GetRobotState_Request * msg)
{
  if (!msg) {
    return false;
  }
  // channel
  // stop
  // mode
  // interval
  // io_state
  // position
  // detail_motion_pos
  // pos_sum
  // io_port
  if (!rosidl_runtime_c__String__Sequence__init(&msg->io_port, 0)) {
    tl_ros2_interface__srv__GetRobotState_Request__fini(msg);
    return false;
  }
  // optional
  if (!rosidl_runtime_c__String__Sequence__init(&msg->optional, 0)) {
    tl_ros2_interface__srv__GetRobotState_Request__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__GetRobotState_Request__fini(tl_ros2_interface__srv__GetRobotState_Request * msg)
{
  if (!msg) {
    return;
  }
  // channel
  // stop
  // mode
  // interval
  // io_state
  // position
  // detail_motion_pos
  // pos_sum
  // io_port
  rosidl_runtime_c__String__Sequence__fini(&msg->io_port);
  // optional
  rosidl_runtime_c__String__Sequence__fini(&msg->optional);
}

bool
tl_ros2_interface__srv__GetRobotState_Request__are_equal(const tl_ros2_interface__srv__GetRobotState_Request * lhs, const tl_ros2_interface__srv__GetRobotState_Request * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // channel
  if (lhs->channel != rhs->channel) {
    return false;
  }
  // stop
  if (lhs->stop != rhs->stop) {
    return false;
  }
  // mode
  if (lhs->mode != rhs->mode) {
    return false;
  }
  // interval
  if (lhs->interval != rhs->interval) {
    return false;
  }
  // io_state
  if (lhs->io_state != rhs->io_state) {
    return false;
  }
  // position
  if (lhs->position != rhs->position) {
    return false;
  }
  // detail_motion_pos
  if (lhs->detail_motion_pos != rhs->detail_motion_pos) {
    return false;
  }
  // pos_sum
  if (lhs->pos_sum != rhs->pos_sum) {
    return false;
  }
  // io_port
  if (!rosidl_runtime_c__String__Sequence__are_equal(
      &(lhs->io_port), &(rhs->io_port)))
  {
    return false;
  }
  // optional
  if (!rosidl_runtime_c__String__Sequence__are_equal(
      &(lhs->optional), &(rhs->optional)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__GetRobotState_Request__copy(
  const tl_ros2_interface__srv__GetRobotState_Request * input,
  tl_ros2_interface__srv__GetRobotState_Request * output)
{
  if (!input || !output) {
    return false;
  }
  // channel
  output->channel = input->channel;
  // stop
  output->stop = input->stop;
  // mode
  output->mode = input->mode;
  // interval
  output->interval = input->interval;
  // io_state
  output->io_state = input->io_state;
  // position
  output->position = input->position;
  // detail_motion_pos
  output->detail_motion_pos = input->detail_motion_pos;
  // pos_sum
  output->pos_sum = input->pos_sum;
  // io_port
  if (!rosidl_runtime_c__String__Sequence__copy(
      &(input->io_port), &(output->io_port)))
  {
    return false;
  }
  // optional
  if (!rosidl_runtime_c__String__Sequence__copy(
      &(input->optional), &(output->optional)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__srv__GetRobotState_Request *
tl_ros2_interface__srv__GetRobotState_Request__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetRobotState_Request * msg = (tl_ros2_interface__srv__GetRobotState_Request *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetRobotState_Request), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__GetRobotState_Request));
  bool success = tl_ros2_interface__srv__GetRobotState_Request__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__GetRobotState_Request__destroy(tl_ros2_interface__srv__GetRobotState_Request * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__GetRobotState_Request__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__GetRobotState_Request__Sequence__init(tl_ros2_interface__srv__GetRobotState_Request__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetRobotState_Request * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__GetRobotState_Request *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__GetRobotState_Request), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__GetRobotState_Request__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__GetRobotState_Request__fini(&data[i - 1]);
      }
      allocator.deallocate(data, allocator.state);
      return false;
    }
  }
  array->data = data;
  array->size = size;
  array->capacity = size;
  return true;
}

void
tl_ros2_interface__srv__GetRobotState_Request__Sequence__fini(tl_ros2_interface__srv__GetRobotState_Request__Sequence * array)
{
  if (!array) {
    return;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();

  if (array->data) {
    // ensure that data and capacity values are consistent
    assert(array->capacity > 0);
    // finalize all array elements
    for (size_t i = 0; i < array->capacity; ++i) {
      tl_ros2_interface__srv__GetRobotState_Request__fini(&array->data[i]);
    }
    allocator.deallocate(array->data, allocator.state);
    array->data = NULL;
    array->size = 0;
    array->capacity = 0;
  } else {
    // ensure that data, size, and capacity values are consistent
    assert(0 == array->size);
    assert(0 == array->capacity);
  }
}

tl_ros2_interface__srv__GetRobotState_Request__Sequence *
tl_ros2_interface__srv__GetRobotState_Request__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetRobotState_Request__Sequence * array = (tl_ros2_interface__srv__GetRobotState_Request__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetRobotState_Request__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__GetRobotState_Request__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__GetRobotState_Request__Sequence__destroy(tl_ros2_interface__srv__GetRobotState_Request__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__GetRobotState_Request__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__GetRobotState_Request__Sequence__are_equal(const tl_ros2_interface__srv__GetRobotState_Request__Sequence * lhs, const tl_ros2_interface__srv__GetRobotState_Request__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__GetRobotState_Request__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__GetRobotState_Request__Sequence__copy(
  const tl_ros2_interface__srv__GetRobotState_Request__Sequence * input,
  tl_ros2_interface__srv__GetRobotState_Request__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__GetRobotState_Request);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__GetRobotState_Request * data =
      (tl_ros2_interface__srv__GetRobotState_Request *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__GetRobotState_Request__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__GetRobotState_Request__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__GetRobotState_Request__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}


// Include directives for member types
// Member `message`
// already included above
// #include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__srv__GetRobotState_Response__init(tl_ros2_interface__srv__GetRobotState_Response * msg)
{
  if (!msg) {
    return false;
  }
  // success
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__srv__GetRobotState_Response__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__GetRobotState_Response__fini(tl_ros2_interface__srv__GetRobotState_Response * msg)
{
  if (!msg) {
    return;
  }
  // success
  // message
  rosidl_runtime_c__String__fini(&msg->message);
}

bool
tl_ros2_interface__srv__GetRobotState_Response__are_equal(const tl_ros2_interface__srv__GetRobotState_Response * lhs, const tl_ros2_interface__srv__GetRobotState_Response * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // success
  if (lhs->success != rhs->success) {
    return false;
  }
  // message
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->message), &(rhs->message)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__GetRobotState_Response__copy(
  const tl_ros2_interface__srv__GetRobotState_Response * input,
  tl_ros2_interface__srv__GetRobotState_Response * output)
{
  if (!input || !output) {
    return false;
  }
  // success
  output->success = input->success;
  // message
  if (!rosidl_runtime_c__String__copy(
      &(input->message), &(output->message)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__srv__GetRobotState_Response *
tl_ros2_interface__srv__GetRobotState_Response__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetRobotState_Response * msg = (tl_ros2_interface__srv__GetRobotState_Response *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetRobotState_Response), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__GetRobotState_Response));
  bool success = tl_ros2_interface__srv__GetRobotState_Response__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__GetRobotState_Response__destroy(tl_ros2_interface__srv__GetRobotState_Response * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__GetRobotState_Response__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__GetRobotState_Response__Sequence__init(tl_ros2_interface__srv__GetRobotState_Response__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetRobotState_Response * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__GetRobotState_Response *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__GetRobotState_Response), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__GetRobotState_Response__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__GetRobotState_Response__fini(&data[i - 1]);
      }
      allocator.deallocate(data, allocator.state);
      return false;
    }
  }
  array->data = data;
  array->size = size;
  array->capacity = size;
  return true;
}

void
tl_ros2_interface__srv__GetRobotState_Response__Sequence__fini(tl_ros2_interface__srv__GetRobotState_Response__Sequence * array)
{
  if (!array) {
    return;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();

  if (array->data) {
    // ensure that data and capacity values are consistent
    assert(array->capacity > 0);
    // finalize all array elements
    for (size_t i = 0; i < array->capacity; ++i) {
      tl_ros2_interface__srv__GetRobotState_Response__fini(&array->data[i]);
    }
    allocator.deallocate(array->data, allocator.state);
    array->data = NULL;
    array->size = 0;
    array->capacity = 0;
  } else {
    // ensure that data, size, and capacity values are consistent
    assert(0 == array->size);
    assert(0 == array->capacity);
  }
}

tl_ros2_interface__srv__GetRobotState_Response__Sequence *
tl_ros2_interface__srv__GetRobotState_Response__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetRobotState_Response__Sequence * array = (tl_ros2_interface__srv__GetRobotState_Response__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetRobotState_Response__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__GetRobotState_Response__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__GetRobotState_Response__Sequence__destroy(tl_ros2_interface__srv__GetRobotState_Response__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__GetRobotState_Response__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__GetRobotState_Response__Sequence__are_equal(const tl_ros2_interface__srv__GetRobotState_Response__Sequence * lhs, const tl_ros2_interface__srv__GetRobotState_Response__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__GetRobotState_Response__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__GetRobotState_Response__Sequence__copy(
  const tl_ros2_interface__srv__GetRobotState_Response__Sequence * input,
  tl_ros2_interface__srv__GetRobotState_Response__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__GetRobotState_Response);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__GetRobotState_Response * data =
      (tl_ros2_interface__srv__GetRobotState_Response *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__GetRobotState_Response__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__GetRobotState_Response__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__GetRobotState_Response__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
