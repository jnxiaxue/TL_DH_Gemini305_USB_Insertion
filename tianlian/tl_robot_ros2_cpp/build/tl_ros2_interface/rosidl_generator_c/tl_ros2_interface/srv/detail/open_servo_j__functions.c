// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:srv/OpenServoJ.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/srv/detail/open_servo_j__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"

// Include directives for member types
// Member `vmax`
// Member `amax`
// Member `jmax`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

bool
tl_ros2_interface__srv__OpenServoJ_Request__init(tl_ros2_interface__srv__OpenServoJ_Request * msg)
{
  if (!msg) {
    return false;
  }
  // vmax
  if (!rosidl_runtime_c__double__Sequence__init(&msg->vmax, 0)) {
    tl_ros2_interface__srv__OpenServoJ_Request__fini(msg);
    return false;
  }
  // amax
  if (!rosidl_runtime_c__double__Sequence__init(&msg->amax, 0)) {
    tl_ros2_interface__srv__OpenServoJ_Request__fini(msg);
    return false;
  }
  // jmax
  if (!rosidl_runtime_c__double__Sequence__init(&msg->jmax, 0)) {
    tl_ros2_interface__srv__OpenServoJ_Request__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__OpenServoJ_Request__fini(tl_ros2_interface__srv__OpenServoJ_Request * msg)
{
  if (!msg) {
    return;
  }
  // vmax
  rosidl_runtime_c__double__Sequence__fini(&msg->vmax);
  // amax
  rosidl_runtime_c__double__Sequence__fini(&msg->amax);
  // jmax
  rosidl_runtime_c__double__Sequence__fini(&msg->jmax);
}

bool
tl_ros2_interface__srv__OpenServoJ_Request__are_equal(const tl_ros2_interface__srv__OpenServoJ_Request * lhs, const tl_ros2_interface__srv__OpenServoJ_Request * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // vmax
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->vmax), &(rhs->vmax)))
  {
    return false;
  }
  // amax
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->amax), &(rhs->amax)))
  {
    return false;
  }
  // jmax
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->jmax), &(rhs->jmax)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__OpenServoJ_Request__copy(
  const tl_ros2_interface__srv__OpenServoJ_Request * input,
  tl_ros2_interface__srv__OpenServoJ_Request * output)
{
  if (!input || !output) {
    return false;
  }
  // vmax
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->vmax), &(output->vmax)))
  {
    return false;
  }
  // amax
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->amax), &(output->amax)))
  {
    return false;
  }
  // jmax
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->jmax), &(output->jmax)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__srv__OpenServoJ_Request *
tl_ros2_interface__srv__OpenServoJ_Request__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__OpenServoJ_Request * msg = (tl_ros2_interface__srv__OpenServoJ_Request *)allocator.allocate(sizeof(tl_ros2_interface__srv__OpenServoJ_Request), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__OpenServoJ_Request));
  bool success = tl_ros2_interface__srv__OpenServoJ_Request__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__OpenServoJ_Request__destroy(tl_ros2_interface__srv__OpenServoJ_Request * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__OpenServoJ_Request__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__OpenServoJ_Request__Sequence__init(tl_ros2_interface__srv__OpenServoJ_Request__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__OpenServoJ_Request * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__OpenServoJ_Request *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__OpenServoJ_Request), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__OpenServoJ_Request__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__OpenServoJ_Request__fini(&data[i - 1]);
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
tl_ros2_interface__srv__OpenServoJ_Request__Sequence__fini(tl_ros2_interface__srv__OpenServoJ_Request__Sequence * array)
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
      tl_ros2_interface__srv__OpenServoJ_Request__fini(&array->data[i]);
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

tl_ros2_interface__srv__OpenServoJ_Request__Sequence *
tl_ros2_interface__srv__OpenServoJ_Request__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__OpenServoJ_Request__Sequence * array = (tl_ros2_interface__srv__OpenServoJ_Request__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__OpenServoJ_Request__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__OpenServoJ_Request__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__OpenServoJ_Request__Sequence__destroy(tl_ros2_interface__srv__OpenServoJ_Request__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__OpenServoJ_Request__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__OpenServoJ_Request__Sequence__are_equal(const tl_ros2_interface__srv__OpenServoJ_Request__Sequence * lhs, const tl_ros2_interface__srv__OpenServoJ_Request__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__OpenServoJ_Request__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__OpenServoJ_Request__Sequence__copy(
  const tl_ros2_interface__srv__OpenServoJ_Request__Sequence * input,
  tl_ros2_interface__srv__OpenServoJ_Request__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__OpenServoJ_Request);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__OpenServoJ_Request * data =
      (tl_ros2_interface__srv__OpenServoJ_Request *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__OpenServoJ_Request__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__OpenServoJ_Request__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__OpenServoJ_Request__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}


// Include directives for member types
// Member `message`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__srv__OpenServoJ_Response__init(tl_ros2_interface__srv__OpenServoJ_Response * msg)
{
  if (!msg) {
    return false;
  }
  // success
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__srv__OpenServoJ_Response__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__OpenServoJ_Response__fini(tl_ros2_interface__srv__OpenServoJ_Response * msg)
{
  if (!msg) {
    return;
  }
  // success
  // message
  rosidl_runtime_c__String__fini(&msg->message);
}

bool
tl_ros2_interface__srv__OpenServoJ_Response__are_equal(const tl_ros2_interface__srv__OpenServoJ_Response * lhs, const tl_ros2_interface__srv__OpenServoJ_Response * rhs)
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
tl_ros2_interface__srv__OpenServoJ_Response__copy(
  const tl_ros2_interface__srv__OpenServoJ_Response * input,
  tl_ros2_interface__srv__OpenServoJ_Response * output)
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

tl_ros2_interface__srv__OpenServoJ_Response *
tl_ros2_interface__srv__OpenServoJ_Response__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__OpenServoJ_Response * msg = (tl_ros2_interface__srv__OpenServoJ_Response *)allocator.allocate(sizeof(tl_ros2_interface__srv__OpenServoJ_Response), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__OpenServoJ_Response));
  bool success = tl_ros2_interface__srv__OpenServoJ_Response__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__OpenServoJ_Response__destroy(tl_ros2_interface__srv__OpenServoJ_Response * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__OpenServoJ_Response__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__OpenServoJ_Response__Sequence__init(tl_ros2_interface__srv__OpenServoJ_Response__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__OpenServoJ_Response * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__OpenServoJ_Response *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__OpenServoJ_Response), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__OpenServoJ_Response__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__OpenServoJ_Response__fini(&data[i - 1]);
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
tl_ros2_interface__srv__OpenServoJ_Response__Sequence__fini(tl_ros2_interface__srv__OpenServoJ_Response__Sequence * array)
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
      tl_ros2_interface__srv__OpenServoJ_Response__fini(&array->data[i]);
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

tl_ros2_interface__srv__OpenServoJ_Response__Sequence *
tl_ros2_interface__srv__OpenServoJ_Response__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__OpenServoJ_Response__Sequence * array = (tl_ros2_interface__srv__OpenServoJ_Response__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__OpenServoJ_Response__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__OpenServoJ_Response__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__OpenServoJ_Response__Sequence__destroy(tl_ros2_interface__srv__OpenServoJ_Response__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__OpenServoJ_Response__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__OpenServoJ_Response__Sequence__are_equal(const tl_ros2_interface__srv__OpenServoJ_Response__Sequence * lhs, const tl_ros2_interface__srv__OpenServoJ_Response__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__OpenServoJ_Response__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__OpenServoJ_Response__Sequence__copy(
  const tl_ros2_interface__srv__OpenServoJ_Response__Sequence * input,
  tl_ros2_interface__srv__OpenServoJ_Response__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__OpenServoJ_Response);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__OpenServoJ_Response * data =
      (tl_ros2_interface__srv__OpenServoJ_Response *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__OpenServoJ_Response__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__OpenServoJ_Response__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__OpenServoJ_Response__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
