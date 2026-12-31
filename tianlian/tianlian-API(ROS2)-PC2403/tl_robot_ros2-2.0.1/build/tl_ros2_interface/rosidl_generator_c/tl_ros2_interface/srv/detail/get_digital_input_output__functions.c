// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:srv/GetDigitalInputOutput.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/srv/detail/get_digital_input_output__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Request__init(tl_ros2_interface__srv__GetDigitalInputOutput_Request * msg)
{
  if (!msg) {
    return false;
  }
  // structure_needs_at_least_one_member
  return true;
}

void
tl_ros2_interface__srv__GetDigitalInputOutput_Request__fini(tl_ros2_interface__srv__GetDigitalInputOutput_Request * msg)
{
  if (!msg) {
    return;
  }
  // structure_needs_at_least_one_member
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Request__are_equal(const tl_ros2_interface__srv__GetDigitalInputOutput_Request * lhs, const tl_ros2_interface__srv__GetDigitalInputOutput_Request * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // structure_needs_at_least_one_member
  if (lhs->structure_needs_at_least_one_member != rhs->structure_needs_at_least_one_member) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Request__copy(
  const tl_ros2_interface__srv__GetDigitalInputOutput_Request * input,
  tl_ros2_interface__srv__GetDigitalInputOutput_Request * output)
{
  if (!input || !output) {
    return false;
  }
  // structure_needs_at_least_one_member
  output->structure_needs_at_least_one_member = input->structure_needs_at_least_one_member;
  return true;
}

tl_ros2_interface__srv__GetDigitalInputOutput_Request *
tl_ros2_interface__srv__GetDigitalInputOutput_Request__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetDigitalInputOutput_Request * msg = (tl_ros2_interface__srv__GetDigitalInputOutput_Request *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Request), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Request));
  bool success = tl_ros2_interface__srv__GetDigitalInputOutput_Request__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__GetDigitalInputOutput_Request__destroy(tl_ros2_interface__srv__GetDigitalInputOutput_Request * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Request__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__init(tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetDigitalInputOutput_Request * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__GetDigitalInputOutput_Request *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Request), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__GetDigitalInputOutput_Request__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__GetDigitalInputOutput_Request__fini(&data[i - 1]);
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
tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__fini(tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * array)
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
      tl_ros2_interface__srv__GetDigitalInputOutput_Request__fini(&array->data[i]);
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

tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence *
tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * array = (tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__destroy(tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__are_equal(const tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * lhs, const tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__GetDigitalInputOutput_Request__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence__copy(
  const tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * input,
  tl_ros2_interface__srv__GetDigitalInputOutput_Request__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Request);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__GetDigitalInputOutput_Request * data =
      (tl_ros2_interface__srv__GetDigitalInputOutput_Request *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__GetDigitalInputOutput_Request__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__GetDigitalInputOutput_Request__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__GetDigitalInputOutput_Request__copy(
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
// Member `input`
// Member `output`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Response__init(tl_ros2_interface__srv__GetDigitalInputOutput_Response * msg)
{
  if (!msg) {
    return false;
  }
  // success
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(msg);
    return false;
  }
  // input
  if (!rosidl_runtime_c__int32__Sequence__init(&msg->input, 0)) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(msg);
    return false;
  }
  // output
  if (!rosidl_runtime_c__int32__Sequence__init(&msg->output, 0)) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(tl_ros2_interface__srv__GetDigitalInputOutput_Response * msg)
{
  if (!msg) {
    return;
  }
  // success
  // message
  rosidl_runtime_c__String__fini(&msg->message);
  // input
  rosidl_runtime_c__int32__Sequence__fini(&msg->input);
  // output
  rosidl_runtime_c__int32__Sequence__fini(&msg->output);
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Response__are_equal(const tl_ros2_interface__srv__GetDigitalInputOutput_Response * lhs, const tl_ros2_interface__srv__GetDigitalInputOutput_Response * rhs)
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
  // input
  if (!rosidl_runtime_c__int32__Sequence__are_equal(
      &(lhs->input), &(rhs->input)))
  {
    return false;
  }
  // output
  if (!rosidl_runtime_c__int32__Sequence__are_equal(
      &(lhs->output), &(rhs->output)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Response__copy(
  const tl_ros2_interface__srv__GetDigitalInputOutput_Response * input,
  tl_ros2_interface__srv__GetDigitalInputOutput_Response * output)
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
  // input
  if (!rosidl_runtime_c__int32__Sequence__copy(
      &(input->input), &(output->input)))
  {
    return false;
  }
  // output
  if (!rosidl_runtime_c__int32__Sequence__copy(
      &(input->output), &(output->output)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__srv__GetDigitalInputOutput_Response *
tl_ros2_interface__srv__GetDigitalInputOutput_Response__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetDigitalInputOutput_Response * msg = (tl_ros2_interface__srv__GetDigitalInputOutput_Response *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Response), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Response));
  bool success = tl_ros2_interface__srv__GetDigitalInputOutput_Response__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__GetDigitalInputOutput_Response__destroy(tl_ros2_interface__srv__GetDigitalInputOutput_Response * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__init(tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetDigitalInputOutput_Response * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__GetDigitalInputOutput_Response *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Response), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__GetDigitalInputOutput_Response__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(&data[i - 1]);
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
tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__fini(tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * array)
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
      tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(&array->data[i]);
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

tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence *
tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * array = (tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__destroy(tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__are_equal(const tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * lhs, const tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__GetDigitalInputOutput_Response__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence__copy(
  const tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * input,
  tl_ros2_interface__srv__GetDigitalInputOutput_Response__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__GetDigitalInputOutput_Response);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__GetDigitalInputOutput_Response * data =
      (tl_ros2_interface__srv__GetDigitalInputOutput_Response *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__GetDigitalInputOutput_Response__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__GetDigitalInputOutput_Response__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__GetDigitalInputOutput_Response__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
