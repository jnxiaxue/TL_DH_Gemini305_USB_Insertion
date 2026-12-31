// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/JointMonitor.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/joint_monitor__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `header`
#include "std_msgs/msg/detail/header__functions.h"

bool
tl_ros2_interface__msg__JointMonitor__init(tl_ros2_interface__msg__JointMonitor * msg)
{
  if (!msg) {
    return false;
  }
  // header
  if (!std_msgs__msg__Header__init(&msg->header)) {
    tl_ros2_interface__msg__JointMonitor__fini(msg);
    return false;
  }
  // motor_current
  // temperature
  // joint_voltage
  return true;
}

void
tl_ros2_interface__msg__JointMonitor__fini(tl_ros2_interface__msg__JointMonitor * msg)
{
  if (!msg) {
    return;
  }
  // header
  std_msgs__msg__Header__fini(&msg->header);
  // motor_current
  // temperature
  // joint_voltage
}

bool
tl_ros2_interface__msg__JointMonitor__are_equal(const tl_ros2_interface__msg__JointMonitor * lhs, const tl_ros2_interface__msg__JointMonitor * rhs)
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
  // motor_current
  for (size_t i = 0; i < 7; ++i) {
    if (lhs->motor_current[i] != rhs->motor_current[i]) {
      return false;
    }
  }
  // temperature
  for (size_t i = 0; i < 7; ++i) {
    if (lhs->temperature[i] != rhs->temperature[i]) {
      return false;
    }
  }
  // joint_voltage
  for (size_t i = 0; i < 7; ++i) {
    if (lhs->joint_voltage[i] != rhs->joint_voltage[i]) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__JointMonitor__copy(
  const tl_ros2_interface__msg__JointMonitor * input,
  tl_ros2_interface__msg__JointMonitor * output)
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
  // motor_current
  for (size_t i = 0; i < 7; ++i) {
    output->motor_current[i] = input->motor_current[i];
  }
  // temperature
  for (size_t i = 0; i < 7; ++i) {
    output->temperature[i] = input->temperature[i];
  }
  // joint_voltage
  for (size_t i = 0; i < 7; ++i) {
    output->joint_voltage[i] = input->joint_voltage[i];
  }
  return true;
}

tl_ros2_interface__msg__JointMonitor *
tl_ros2_interface__msg__JointMonitor__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__JointMonitor * msg = (tl_ros2_interface__msg__JointMonitor *)allocator.allocate(sizeof(tl_ros2_interface__msg__JointMonitor), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__JointMonitor));
  bool success = tl_ros2_interface__msg__JointMonitor__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__JointMonitor__destroy(tl_ros2_interface__msg__JointMonitor * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__JointMonitor__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__JointMonitor__Sequence__init(tl_ros2_interface__msg__JointMonitor__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__JointMonitor * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__JointMonitor *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__JointMonitor), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__JointMonitor__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__JointMonitor__fini(&data[i - 1]);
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
tl_ros2_interface__msg__JointMonitor__Sequence__fini(tl_ros2_interface__msg__JointMonitor__Sequence * array)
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
      tl_ros2_interface__msg__JointMonitor__fini(&array->data[i]);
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

tl_ros2_interface__msg__JointMonitor__Sequence *
tl_ros2_interface__msg__JointMonitor__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__JointMonitor__Sequence * array = (tl_ros2_interface__msg__JointMonitor__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__JointMonitor__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__JointMonitor__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__JointMonitor__Sequence__destroy(tl_ros2_interface__msg__JointMonitor__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__JointMonitor__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__JointMonitor__Sequence__are_equal(const tl_ros2_interface__msg__JointMonitor__Sequence * lhs, const tl_ros2_interface__msg__JointMonitor__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__JointMonitor__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__JointMonitor__Sequence__copy(
  const tl_ros2_interface__msg__JointMonitor__Sequence * input,
  tl_ros2_interface__msg__JointMonitor__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__JointMonitor);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__JointMonitor * data =
      (tl_ros2_interface__msg__JointMonitor *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__JointMonitor__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__JointMonitor__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__JointMonitor__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
