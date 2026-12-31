// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:srv/Ik.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/srv/detail/ik__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"

// Include directives for member types
// Member `pose`
#include "tl_ros2_interface/msg/detail/cartesian_pose__functions.h"
// Member `reference_pos`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

bool
tl_ros2_interface__srv__Ik_Request__init(tl_ros2_interface__srv__Ik_Request * msg)
{
  if (!msg) {
    return false;
  }
  // frame
  // pose
  if (!tl_ros2_interface__msg__CartesianPose__init(&msg->pose)) {
    tl_ros2_interface__srv__Ik_Request__fini(msg);
    return false;
  }
  // form
  // reference_pos
  if (!rosidl_runtime_c__double__Sequence__init(&msg->reference_pos, 0)) {
    tl_ros2_interface__srv__Ik_Request__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__Ik_Request__fini(tl_ros2_interface__srv__Ik_Request * msg)
{
  if (!msg) {
    return;
  }
  // frame
  // pose
  tl_ros2_interface__msg__CartesianPose__fini(&msg->pose);
  // form
  // reference_pos
  rosidl_runtime_c__double__Sequence__fini(&msg->reference_pos);
}

bool
tl_ros2_interface__srv__Ik_Request__are_equal(const tl_ros2_interface__srv__Ik_Request * lhs, const tl_ros2_interface__srv__Ik_Request * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // frame
  if (lhs->frame != rhs->frame) {
    return false;
  }
  // pose
  if (!tl_ros2_interface__msg__CartesianPose__are_equal(
      &(lhs->pose), &(rhs->pose)))
  {
    return false;
  }
  // form
  if (lhs->form != rhs->form) {
    return false;
  }
  // reference_pos
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->reference_pos), &(rhs->reference_pos)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__Ik_Request__copy(
  const tl_ros2_interface__srv__Ik_Request * input,
  tl_ros2_interface__srv__Ik_Request * output)
{
  if (!input || !output) {
    return false;
  }
  // frame
  output->frame = input->frame;
  // pose
  if (!tl_ros2_interface__msg__CartesianPose__copy(
      &(input->pose), &(output->pose)))
  {
    return false;
  }
  // form
  output->form = input->form;
  // reference_pos
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->reference_pos), &(output->reference_pos)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__srv__Ik_Request *
tl_ros2_interface__srv__Ik_Request__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__Ik_Request * msg = (tl_ros2_interface__srv__Ik_Request *)allocator.allocate(sizeof(tl_ros2_interface__srv__Ik_Request), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__Ik_Request));
  bool success = tl_ros2_interface__srv__Ik_Request__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__Ik_Request__destroy(tl_ros2_interface__srv__Ik_Request * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__Ik_Request__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__Ik_Request__Sequence__init(tl_ros2_interface__srv__Ik_Request__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__Ik_Request * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__Ik_Request *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__Ik_Request), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__Ik_Request__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__Ik_Request__fini(&data[i - 1]);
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
tl_ros2_interface__srv__Ik_Request__Sequence__fini(tl_ros2_interface__srv__Ik_Request__Sequence * array)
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
      tl_ros2_interface__srv__Ik_Request__fini(&array->data[i]);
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

tl_ros2_interface__srv__Ik_Request__Sequence *
tl_ros2_interface__srv__Ik_Request__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__Ik_Request__Sequence * array = (tl_ros2_interface__srv__Ik_Request__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__Ik_Request__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__Ik_Request__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__Ik_Request__Sequence__destroy(tl_ros2_interface__srv__Ik_Request__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__Ik_Request__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__Ik_Request__Sequence__are_equal(const tl_ros2_interface__srv__Ik_Request__Sequence * lhs, const tl_ros2_interface__srv__Ik_Request__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__Ik_Request__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__Ik_Request__Sequence__copy(
  const tl_ros2_interface__srv__Ik_Request__Sequence * input,
  tl_ros2_interface__srv__Ik_Request__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__Ik_Request);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__Ik_Request * data =
      (tl_ros2_interface__srv__Ik_Request *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__Ik_Request__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__Ik_Request__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__Ik_Request__copy(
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
tl_ros2_interface__srv__Ik_Response__init(tl_ros2_interface__srv__Ik_Response * msg)
{
  if (!msg) {
    return false;
  }
  // status
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__srv__Ik_Response__fini(msg);
    return false;
  }
  // joints
  return true;
}

void
tl_ros2_interface__srv__Ik_Response__fini(tl_ros2_interface__srv__Ik_Response * msg)
{
  if (!msg) {
    return;
  }
  // status
  // message
  rosidl_runtime_c__String__fini(&msg->message);
  // joints
}

bool
tl_ros2_interface__srv__Ik_Response__are_equal(const tl_ros2_interface__srv__Ik_Response * lhs, const tl_ros2_interface__srv__Ik_Response * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // status
  if (lhs->status != rhs->status) {
    return false;
  }
  // message
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->message), &(rhs->message)))
  {
    return false;
  }
  // joints
  for (size_t i = 0; i < 7; ++i) {
    if (lhs->joints[i] != rhs->joints[i]) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__Ik_Response__copy(
  const tl_ros2_interface__srv__Ik_Response * input,
  tl_ros2_interface__srv__Ik_Response * output)
{
  if (!input || !output) {
    return false;
  }
  // status
  output->status = input->status;
  // message
  if (!rosidl_runtime_c__String__copy(
      &(input->message), &(output->message)))
  {
    return false;
  }
  // joints
  for (size_t i = 0; i < 7; ++i) {
    output->joints[i] = input->joints[i];
  }
  return true;
}

tl_ros2_interface__srv__Ik_Response *
tl_ros2_interface__srv__Ik_Response__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__Ik_Response * msg = (tl_ros2_interface__srv__Ik_Response *)allocator.allocate(sizeof(tl_ros2_interface__srv__Ik_Response), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__Ik_Response));
  bool success = tl_ros2_interface__srv__Ik_Response__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__Ik_Response__destroy(tl_ros2_interface__srv__Ik_Response * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__Ik_Response__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__Ik_Response__Sequence__init(tl_ros2_interface__srv__Ik_Response__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__Ik_Response * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__Ik_Response *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__Ik_Response), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__Ik_Response__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__Ik_Response__fini(&data[i - 1]);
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
tl_ros2_interface__srv__Ik_Response__Sequence__fini(tl_ros2_interface__srv__Ik_Response__Sequence * array)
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
      tl_ros2_interface__srv__Ik_Response__fini(&array->data[i]);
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

tl_ros2_interface__srv__Ik_Response__Sequence *
tl_ros2_interface__srv__Ik_Response__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__Ik_Response__Sequence * array = (tl_ros2_interface__srv__Ik_Response__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__Ik_Response__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__Ik_Response__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__Ik_Response__Sequence__destroy(tl_ros2_interface__srv__Ik_Response__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__Ik_Response__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__Ik_Response__Sequence__are_equal(const tl_ros2_interface__srv__Ik_Response__Sequence * lhs, const tl_ros2_interface__srv__Ik_Response__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__Ik_Response__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__Ik_Response__Sequence__copy(
  const tl_ros2_interface__srv__Ik_Response__Sequence * input,
  tl_ros2_interface__srv__Ik_Response__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__Ik_Response);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__Ik_Response * data =
      (tl_ros2_interface__srv__Ik_Response *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__Ik_Response__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__Ik_Response__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__Ik_Response__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
