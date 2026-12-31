// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/ErrorInfo.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/error_info__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `header`
#include "std_msgs/msg/detail/header__functions.h"
// Member `message`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__msg__ErrorInfo__init(tl_ros2_interface__msg__ErrorInfo * msg)
{
  if (!msg) {
    return false;
  }
  // header
  if (!std_msgs__msg__Header__init(&msg->header)) {
    tl_ros2_interface__msg__ErrorInfo__fini(msg);
    return false;
  }
  // message_type
  // message_code
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__msg__ErrorInfo__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__msg__ErrorInfo__fini(tl_ros2_interface__msg__ErrorInfo * msg)
{
  if (!msg) {
    return;
  }
  // header
  std_msgs__msg__Header__fini(&msg->header);
  // message_type
  // message_code
  // message
  rosidl_runtime_c__String__fini(&msg->message);
}

bool
tl_ros2_interface__msg__ErrorInfo__are_equal(const tl_ros2_interface__msg__ErrorInfo * lhs, const tl_ros2_interface__msg__ErrorInfo * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // header
  if (!std_msgs__msg__Header__are_equal(
      &(lhs->header), &(rhs->header)))
  {
    return false;
  }
  // message_type
  if (lhs->message_type != rhs->message_type) {
    return false;
  }
  // message_code
  if (lhs->message_code != rhs->message_code) {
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
tl_ros2_interface__msg__ErrorInfo__copy(
  const tl_ros2_interface__msg__ErrorInfo * input,
  tl_ros2_interface__msg__ErrorInfo * output)
{
  if (!input || !output) {
    return false;
  }
  // header
  if (!std_msgs__msg__Header__copy(
      &(input->header), &(output->header)))
  {
    return false;
  }
  // message_type
  output->message_type = input->message_type;
  // message_code
  output->message_code = input->message_code;
  // message
  if (!rosidl_runtime_c__String__copy(
      &(input->message), &(output->message)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__msg__ErrorInfo *
tl_ros2_interface__msg__ErrorInfo__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ErrorInfo * msg = (tl_ros2_interface__msg__ErrorInfo *)allocator.allocate(sizeof(tl_ros2_interface__msg__ErrorInfo), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__ErrorInfo));
  bool success = tl_ros2_interface__msg__ErrorInfo__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__ErrorInfo__destroy(tl_ros2_interface__msg__ErrorInfo * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__ErrorInfo__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__ErrorInfo__Sequence__init(tl_ros2_interface__msg__ErrorInfo__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ErrorInfo * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__ErrorInfo *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__ErrorInfo), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__ErrorInfo__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__ErrorInfo__fini(&data[i - 1]);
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
tl_ros2_interface__msg__ErrorInfo__Sequence__fini(tl_ros2_interface__msg__ErrorInfo__Sequence * array)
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
      tl_ros2_interface__msg__ErrorInfo__fini(&array->data[i]);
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

tl_ros2_interface__msg__ErrorInfo__Sequence *
tl_ros2_interface__msg__ErrorInfo__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ErrorInfo__Sequence * array = (tl_ros2_interface__msg__ErrorInfo__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__ErrorInfo__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__ErrorInfo__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__ErrorInfo__Sequence__destroy(tl_ros2_interface__msg__ErrorInfo__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__ErrorInfo__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__ErrorInfo__Sequence__are_equal(const tl_ros2_interface__msg__ErrorInfo__Sequence * lhs, const tl_ros2_interface__msg__ErrorInfo__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__ErrorInfo__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__ErrorInfo__Sequence__copy(
  const tl_ros2_interface__msg__ErrorInfo__Sequence * input,
  tl_ros2_interface__msg__ErrorInfo__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__ErrorInfo);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__ErrorInfo * data =
      (tl_ros2_interface__msg__ErrorInfo *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__ErrorInfo__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__ErrorInfo__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__ErrorInfo__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
