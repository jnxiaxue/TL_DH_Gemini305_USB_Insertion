// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/JobFileName.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/job_file_name__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `file_name`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__msg__JobFileName__init(tl_ros2_interface__msg__JobFileName * msg)
{
  if (!msg) {
    return false;
  }
  // file_name
  if (!rosidl_runtime_c__String__Sequence__init(&msg->file_name, 0)) {
    tl_ros2_interface__msg__JobFileName__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__msg__JobFileName__fini(tl_ros2_interface__msg__JobFileName * msg)
{
  if (!msg) {
    return;
  }
  // file_name
  rosidl_runtime_c__String__Sequence__fini(&msg->file_name);
}

bool
tl_ros2_interface__msg__JobFileName__are_equal(const tl_ros2_interface__msg__JobFileName * lhs, const tl_ros2_interface__msg__JobFileName * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // file_name
  if (!rosidl_runtime_c__String__Sequence__are_equal(
      &(lhs->file_name), &(rhs->file_name)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__JobFileName__copy(
  const tl_ros2_interface__msg__JobFileName * input,
  tl_ros2_interface__msg__JobFileName * output)
{
  if (!input || !output) {
    return false;
  }
  // file_name
  if (!rosidl_runtime_c__String__Sequence__copy(
      &(input->file_name), &(output->file_name)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__msg__JobFileName *
tl_ros2_interface__msg__JobFileName__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__JobFileName * msg = (tl_ros2_interface__msg__JobFileName *)allocator.allocate(sizeof(tl_ros2_interface__msg__JobFileName), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__JobFileName));
  bool success = tl_ros2_interface__msg__JobFileName__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__JobFileName__destroy(tl_ros2_interface__msg__JobFileName * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__JobFileName__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__JobFileName__Sequence__init(tl_ros2_interface__msg__JobFileName__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__JobFileName * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__JobFileName *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__JobFileName), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__JobFileName__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__JobFileName__fini(&data[i - 1]);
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
tl_ros2_interface__msg__JobFileName__Sequence__fini(tl_ros2_interface__msg__JobFileName__Sequence * array)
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
      tl_ros2_interface__msg__JobFileName__fini(&array->data[i]);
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

tl_ros2_interface__msg__JobFileName__Sequence *
tl_ros2_interface__msg__JobFileName__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__JobFileName__Sequence * array = (tl_ros2_interface__msg__JobFileName__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__JobFileName__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__JobFileName__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__JobFileName__Sequence__destroy(tl_ros2_interface__msg__JobFileName__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__JobFileName__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__JobFileName__Sequence__are_equal(const tl_ros2_interface__msg__JobFileName__Sequence * lhs, const tl_ros2_interface__msg__JobFileName__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__JobFileName__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__JobFileName__Sequence__copy(
  const tl_ros2_interface__msg__JobFileName__Sequence * input,
  tl_ros2_interface__msg__JobFileName__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__JobFileName);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__JobFileName * data =
      (tl_ros2_interface__msg__JobFileName *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__JobFileName__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__JobFileName__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__JobFileName__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
