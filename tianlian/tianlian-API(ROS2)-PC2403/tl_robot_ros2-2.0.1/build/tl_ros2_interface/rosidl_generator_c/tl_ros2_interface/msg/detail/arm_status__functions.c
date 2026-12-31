// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/ArmStatus.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/arm_status__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `stamp`
#include "builtin_interfaces/msg/detail/time__functions.h"
// Member `run_state`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__msg__ArmStatus__init(tl_ros2_interface__msg__ArmStatus * msg)
{
  if (!msg) {
    return false;
  }
  // stamp
  if (!builtin_interfaces__msg__Time__init(&msg->stamp)) {
    tl_ros2_interface__msg__ArmStatus__fini(msg);
    return false;
  }
  // run_state
  if (!rosidl_runtime_c__String__init(&msg->run_state)) {
    tl_ros2_interface__msg__ArmStatus__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__msg__ArmStatus__fini(tl_ros2_interface__msg__ArmStatus * msg)
{
  if (!msg) {
    return;
  }
  // stamp
  builtin_interfaces__msg__Time__fini(&msg->stamp);
  // run_state
  rosidl_runtime_c__String__fini(&msg->run_state);
}

bool
tl_ros2_interface__msg__ArmStatus__are_equal(const tl_ros2_interface__msg__ArmStatus * lhs, const tl_ros2_interface__msg__ArmStatus * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // stamp
  if (!builtin_interfaces__msg__Time__are_equal(
      &(lhs->stamp), &(rhs->stamp)))
  {
    return false;
  }
  // run_state
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->run_state), &(rhs->run_state)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__ArmStatus__copy(
  const tl_ros2_interface__msg__ArmStatus * input,
  tl_ros2_interface__msg__ArmStatus * output)
{
  if (!input || !output) {
    return false;
  }
  // stamp
  if (!builtin_interfaces__msg__Time__copy(
      &(input->stamp), &(output->stamp)))
  {
    return false;
  }
  // run_state
  if (!rosidl_runtime_c__String__copy(
      &(input->run_state), &(output->run_state)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__msg__ArmStatus *
tl_ros2_interface__msg__ArmStatus__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ArmStatus * msg = (tl_ros2_interface__msg__ArmStatus *)allocator.allocate(sizeof(tl_ros2_interface__msg__ArmStatus), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__ArmStatus));
  bool success = tl_ros2_interface__msg__ArmStatus__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__ArmStatus__destroy(tl_ros2_interface__msg__ArmStatus * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__ArmStatus__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__ArmStatus__Sequence__init(tl_ros2_interface__msg__ArmStatus__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ArmStatus * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__ArmStatus *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__ArmStatus), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__ArmStatus__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__ArmStatus__fini(&data[i - 1]);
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
tl_ros2_interface__msg__ArmStatus__Sequence__fini(tl_ros2_interface__msg__ArmStatus__Sequence * array)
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
      tl_ros2_interface__msg__ArmStatus__fini(&array->data[i]);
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

tl_ros2_interface__msg__ArmStatus__Sequence *
tl_ros2_interface__msg__ArmStatus__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ArmStatus__Sequence * array = (tl_ros2_interface__msg__ArmStatus__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__ArmStatus__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__ArmStatus__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__ArmStatus__Sequence__destroy(tl_ros2_interface__msg__ArmStatus__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__ArmStatus__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__ArmStatus__Sequence__are_equal(const tl_ros2_interface__msg__ArmStatus__Sequence * lhs, const tl_ros2_interface__msg__ArmStatus__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__ArmStatus__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__ArmStatus__Sequence__copy(
  const tl_ros2_interface__msg__ArmStatus__Sequence * input,
  tl_ros2_interface__msg__ArmStatus__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__ArmStatus);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__ArmStatus * data =
      (tl_ros2_interface__msg__ArmStatus *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__ArmStatus__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__ArmStatus__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__ArmStatus__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
