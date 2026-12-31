// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:srv/DragTrajectoryPlayback.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/srv/detail/drag_trajectory_playback__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"

// Include directives for member types
// Member `trajectory_name`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init(tl_ros2_interface__srv__DragTrajectoryPlayback_Request * msg)
{
  if (!msg) {
    return false;
  }
  // trajectory_name
  if (!rosidl_runtime_c__String__init(&msg->trajectory_name)) {
    tl_ros2_interface__srv__DragTrajectoryPlayback_Request__fini(msg);
    return false;
  }
  // velocity
  return true;
}

void
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__fini(tl_ros2_interface__srv__DragTrajectoryPlayback_Request * msg)
{
  if (!msg) {
    return;
  }
  // trajectory_name
  rosidl_runtime_c__String__fini(&msg->trajectory_name);
  // velocity
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__are_equal(const tl_ros2_interface__srv__DragTrajectoryPlayback_Request * lhs, const tl_ros2_interface__srv__DragTrajectoryPlayback_Request * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // trajectory_name
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->trajectory_name), &(rhs->trajectory_name)))
  {
    return false;
  }
  // velocity
  if (lhs->velocity != rhs->velocity) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__copy(
  const tl_ros2_interface__srv__DragTrajectoryPlayback_Request * input,
  tl_ros2_interface__srv__DragTrajectoryPlayback_Request * output)
{
  if (!input || !output) {
    return false;
  }
  // trajectory_name
  if (!rosidl_runtime_c__String__copy(
      &(input->trajectory_name), &(output->trajectory_name)))
  {
    return false;
  }
  // velocity
  output->velocity = input->velocity;
  return true;
}

tl_ros2_interface__srv__DragTrajectoryPlayback_Request *
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__DragTrajectoryPlayback_Request * msg = (tl_ros2_interface__srv__DragTrajectoryPlayback_Request *)allocator.allocate(sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Request), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Request));
  bool success = tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__destroy(tl_ros2_interface__srv__DragTrajectoryPlayback_Request * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__DragTrajectoryPlayback_Request__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__init(tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__DragTrajectoryPlayback_Request * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__DragTrajectoryPlayback_Request *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Request), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__DragTrajectoryPlayback_Request__fini(&data[i - 1]);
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
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__fini(tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * array)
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
      tl_ros2_interface__srv__DragTrajectoryPlayback_Request__fini(&array->data[i]);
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

tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence *
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * array = (tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__destroy(tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__are_equal(const tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * lhs, const tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__DragTrajectoryPlayback_Request__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence__copy(
  const tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * input,
  tl_ros2_interface__srv__DragTrajectoryPlayback_Request__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Request);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__DragTrajectoryPlayback_Request * data =
      (tl_ros2_interface__srv__DragTrajectoryPlayback_Request *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__DragTrajectoryPlayback_Request__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__DragTrajectoryPlayback_Request__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__DragTrajectoryPlayback_Request__copy(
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
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init(tl_ros2_interface__srv__DragTrajectoryPlayback_Response * msg)
{
  if (!msg) {
    return false;
  }
  // success
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__srv__DragTrajectoryPlayback_Response__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__fini(tl_ros2_interface__srv__DragTrajectoryPlayback_Response * msg)
{
  if (!msg) {
    return;
  }
  // success
  // message
  rosidl_runtime_c__String__fini(&msg->message);
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__are_equal(const tl_ros2_interface__srv__DragTrajectoryPlayback_Response * lhs, const tl_ros2_interface__srv__DragTrajectoryPlayback_Response * rhs)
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
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__copy(
  const tl_ros2_interface__srv__DragTrajectoryPlayback_Response * input,
  tl_ros2_interface__srv__DragTrajectoryPlayback_Response * output)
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

tl_ros2_interface__srv__DragTrajectoryPlayback_Response *
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__DragTrajectoryPlayback_Response * msg = (tl_ros2_interface__srv__DragTrajectoryPlayback_Response *)allocator.allocate(sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Response), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Response));
  bool success = tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__destroy(tl_ros2_interface__srv__DragTrajectoryPlayback_Response * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__DragTrajectoryPlayback_Response__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__init(tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__DragTrajectoryPlayback_Response * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__DragTrajectoryPlayback_Response *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Response), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__DragTrajectoryPlayback_Response__fini(&data[i - 1]);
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
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__fini(tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * array)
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
      tl_ros2_interface__srv__DragTrajectoryPlayback_Response__fini(&array->data[i]);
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

tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence *
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * array = (tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__destroy(tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__are_equal(const tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * lhs, const tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__DragTrajectoryPlayback_Response__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence__copy(
  const tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * input,
  tl_ros2_interface__srv__DragTrajectoryPlayback_Response__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__DragTrajectoryPlayback_Response);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__DragTrajectoryPlayback_Response * data =
      (tl_ros2_interface__srv__DragTrajectoryPlayback_Response *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__DragTrajectoryPlayback_Response__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__DragTrajectoryPlayback_Response__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__DragTrajectoryPlayback_Response__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
