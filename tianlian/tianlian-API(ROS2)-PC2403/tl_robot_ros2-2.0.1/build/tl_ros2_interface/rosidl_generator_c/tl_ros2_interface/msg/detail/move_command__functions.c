// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/move_command__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `target_pos_value`
#include "rosidl_runtime_c/primitives_sequence_functions.h"
// Member `target_pos_name`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__msg__MoveCommand__init(tl_ros2_interface__msg__MoveCommand * msg)
{
  if (!msg) {
    return false;
  }
  // target_pos_value
  if (!rosidl_runtime_c__double__Sequence__init(&msg->target_pos_value, 0)) {
    tl_ros2_interface__msg__MoveCommand__fini(msg);
    return false;
  }
  // target_pos_name
  if (!rosidl_runtime_c__String__init(&msg->target_pos_name)) {
    tl_ros2_interface__msg__MoveCommand__fini(msg);
    return false;
  }
  // target_pos_type
  // coord
  // velocity
  // velocity_sync
  // acc
  // dec
  // pl
  // time
  // tool_num
  // user_num
  // posidtype
  // configuration
  // spin
  // para_sync
  return true;
}

void
tl_ros2_interface__msg__MoveCommand__fini(tl_ros2_interface__msg__MoveCommand * msg)
{
  if (!msg) {
    return;
  }
  // target_pos_value
  rosidl_runtime_c__double__Sequence__fini(&msg->target_pos_value);
  // target_pos_name
  rosidl_runtime_c__String__fini(&msg->target_pos_name);
  // target_pos_type
  // coord
  // velocity
  // velocity_sync
  // acc
  // dec
  // pl
  // time
  // tool_num
  // user_num
  // posidtype
  // configuration
  // spin
  // para_sync
}

bool
tl_ros2_interface__msg__MoveCommand__are_equal(const tl_ros2_interface__msg__MoveCommand * lhs, const tl_ros2_interface__msg__MoveCommand * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // target_pos_value
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->target_pos_value), &(rhs->target_pos_value)))
  {
    return false;
  }
  // target_pos_name
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->target_pos_name), &(rhs->target_pos_name)))
  {
    return false;
  }
  // target_pos_type
  if (lhs->target_pos_type != rhs->target_pos_type) {
    return false;
  }
  // coord
  if (lhs->coord != rhs->coord) {
    return false;
  }
  // velocity
  if (lhs->velocity != rhs->velocity) {
    return false;
  }
  // velocity_sync
  if (lhs->velocity_sync != rhs->velocity_sync) {
    return false;
  }
  // acc
  if (lhs->acc != rhs->acc) {
    return false;
  }
  // dec
  if (lhs->dec != rhs->dec) {
    return false;
  }
  // pl
  if (lhs->pl != rhs->pl) {
    return false;
  }
  // time
  if (lhs->time != rhs->time) {
    return false;
  }
  // tool_num
  if (lhs->tool_num != rhs->tool_num) {
    return false;
  }
  // user_num
  if (lhs->user_num != rhs->user_num) {
    return false;
  }
  // posidtype
  if (lhs->posidtype != rhs->posidtype) {
    return false;
  }
  // configuration
  if (lhs->configuration != rhs->configuration) {
    return false;
  }
  // spin
  if (lhs->spin != rhs->spin) {
    return false;
  }
  // para_sync
  if (lhs->para_sync != rhs->para_sync) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__MoveCommand__copy(
  const tl_ros2_interface__msg__MoveCommand * input,
  tl_ros2_interface__msg__MoveCommand * output)
{
  if (!input || !output) {
    return false;
  }
  // target_pos_value
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->target_pos_value), &(output->target_pos_value)))
  {
    return false;
  }
  // target_pos_name
  if (!rosidl_runtime_c__String__copy(
      &(input->target_pos_name), &(output->target_pos_name)))
  {
    return false;
  }
  // target_pos_type
  output->target_pos_type = input->target_pos_type;
  // coord
  output->coord = input->coord;
  // velocity
  output->velocity = input->velocity;
  // velocity_sync
  output->velocity_sync = input->velocity_sync;
  // acc
  output->acc = input->acc;
  // dec
  output->dec = input->dec;
  // pl
  output->pl = input->pl;
  // time
  output->time = input->time;
  // tool_num
  output->tool_num = input->tool_num;
  // user_num
  output->user_num = input->user_num;
  // posidtype
  output->posidtype = input->posidtype;
  // configuration
  output->configuration = input->configuration;
  // spin
  output->spin = input->spin;
  // para_sync
  output->para_sync = input->para_sync;
  return true;
}

tl_ros2_interface__msg__MoveCommand *
tl_ros2_interface__msg__MoveCommand__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__MoveCommand * msg = (tl_ros2_interface__msg__MoveCommand *)allocator.allocate(sizeof(tl_ros2_interface__msg__MoveCommand), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__MoveCommand));
  bool success = tl_ros2_interface__msg__MoveCommand__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__MoveCommand__destroy(tl_ros2_interface__msg__MoveCommand * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__MoveCommand__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__MoveCommand__Sequence__init(tl_ros2_interface__msg__MoveCommand__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__MoveCommand * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__MoveCommand *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__MoveCommand), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__MoveCommand__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__MoveCommand__fini(&data[i - 1]);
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
tl_ros2_interface__msg__MoveCommand__Sequence__fini(tl_ros2_interface__msg__MoveCommand__Sequence * array)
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
      tl_ros2_interface__msg__MoveCommand__fini(&array->data[i]);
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

tl_ros2_interface__msg__MoveCommand__Sequence *
tl_ros2_interface__msg__MoveCommand__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__MoveCommand__Sequence * array = (tl_ros2_interface__msg__MoveCommand__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__MoveCommand__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__MoveCommand__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__MoveCommand__Sequence__destroy(tl_ros2_interface__msg__MoveCommand__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__MoveCommand__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__MoveCommand__Sequence__are_equal(const tl_ros2_interface__msg__MoveCommand__Sequence * lhs, const tl_ros2_interface__msg__MoveCommand__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__MoveCommand__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__MoveCommand__Sequence__copy(
  const tl_ros2_interface__msg__MoveCommand__Sequence * input,
  tl_ros2_interface__msg__MoveCommand__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__MoveCommand);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__MoveCommand * data =
      (tl_ros2_interface__msg__MoveCommand *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__MoveCommand__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__MoveCommand__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__MoveCommand__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
