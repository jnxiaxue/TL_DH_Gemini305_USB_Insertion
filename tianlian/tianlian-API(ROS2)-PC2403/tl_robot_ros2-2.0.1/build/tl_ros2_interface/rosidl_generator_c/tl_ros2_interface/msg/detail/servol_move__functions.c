// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/ServolMove.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/servol_move__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `target_pose`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

bool
tl_ros2_interface__msg__ServolMove__init(tl_ros2_interface__msg__ServolMove * msg)
{
  if (!msg) {
    return false;
  }
  // target_pose
  if (!rosidl_runtime_c__double__Sequence__init(&msg->target_pose, 0)) {
    tl_ros2_interface__msg__ServolMove__fini(msg);
    return false;
  }
  // step_size
  // coord
  return true;
}

void
tl_ros2_interface__msg__ServolMove__fini(tl_ros2_interface__msg__ServolMove * msg)
{
  if (!msg) {
    return;
  }
  // target_pose
  rosidl_runtime_c__double__Sequence__fini(&msg->target_pose);
  // step_size
  // coord
}

bool
tl_ros2_interface__msg__ServolMove__are_equal(const tl_ros2_interface__msg__ServolMove * lhs, const tl_ros2_interface__msg__ServolMove * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // target_pose
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->target_pose), &(rhs->target_pose)))
  {
    return false;
  }
  // step_size
  if (lhs->step_size != rhs->step_size) {
    return false;
  }
  // coord
  if (lhs->coord != rhs->coord) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__ServolMove__copy(
  const tl_ros2_interface__msg__ServolMove * input,
  tl_ros2_interface__msg__ServolMove * output)
{
  if (!input || !output) {
    return false;
  }
  // target_pose
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->target_pose), &(output->target_pose)))
  {
    return false;
  }
  // step_size
  output->step_size = input->step_size;
  // coord
  output->coord = input->coord;
  return true;
}

tl_ros2_interface__msg__ServolMove *
tl_ros2_interface__msg__ServolMove__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ServolMove * msg = (tl_ros2_interface__msg__ServolMove *)allocator.allocate(sizeof(tl_ros2_interface__msg__ServolMove), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__ServolMove));
  bool success = tl_ros2_interface__msg__ServolMove__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__ServolMove__destroy(tl_ros2_interface__msg__ServolMove * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__ServolMove__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__ServolMove__Sequence__init(tl_ros2_interface__msg__ServolMove__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ServolMove * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__ServolMove *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__ServolMove), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__ServolMove__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__ServolMove__fini(&data[i - 1]);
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
tl_ros2_interface__msg__ServolMove__Sequence__fini(tl_ros2_interface__msg__ServolMove__Sequence * array)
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
      tl_ros2_interface__msg__ServolMove__fini(&array->data[i]);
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

tl_ros2_interface__msg__ServolMove__Sequence *
tl_ros2_interface__msg__ServolMove__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ServolMove__Sequence * array = (tl_ros2_interface__msg__ServolMove__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__ServolMove__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__ServolMove__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__ServolMove__Sequence__destroy(tl_ros2_interface__msg__ServolMove__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__ServolMove__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__ServolMove__Sequence__are_equal(const tl_ros2_interface__msg__ServolMove__Sequence * lhs, const tl_ros2_interface__msg__ServolMove__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__ServolMove__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__ServolMove__Sequence__copy(
  const tl_ros2_interface__msg__ServolMove__Sequence * input,
  tl_ros2_interface__msg__ServolMove__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__ServolMove);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__ServolMove * data =
      (tl_ros2_interface__msg__ServolMove *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__ServolMove__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__ServolMove__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__ServolMove__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
