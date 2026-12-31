// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/robot_dh_param__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `alpha`
// Member `a`
// Member `theta`
// Member `d`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

bool
tl_ros2_interface__msg__RobotDHParam__init(tl_ros2_interface__msg__RobotDHParam * msg)
{
  if (!msg) {
    return false;
  }
  // alpha
  if (!rosidl_runtime_c__double__Sequence__init(&msg->alpha, 0)) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
    return false;
  }
  // a
  if (!rosidl_runtime_c__double__Sequence__init(&msg->a, 0)) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
    return false;
  }
  // theta
  if (!rosidl_runtime_c__double__Sequence__init(&msg->theta, 0)) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
    return false;
  }
  // d
  if (!rosidl_runtime_c__double__Sequence__init(&msg->d, 0)) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
    return false;
  }
  // euler_angle
  // mounting_angle
  return true;
}

void
tl_ros2_interface__msg__RobotDHParam__fini(tl_ros2_interface__msg__RobotDHParam * msg)
{
  if (!msg) {
    return;
  }
  // alpha
  rosidl_runtime_c__double__Sequence__fini(&msg->alpha);
  // a
  rosidl_runtime_c__double__Sequence__fini(&msg->a);
  // theta
  rosidl_runtime_c__double__Sequence__fini(&msg->theta);
  // d
  rosidl_runtime_c__double__Sequence__fini(&msg->d);
  // euler_angle
  // mounting_angle
}

bool
tl_ros2_interface__msg__RobotDHParam__are_equal(const tl_ros2_interface__msg__RobotDHParam * lhs, const tl_ros2_interface__msg__RobotDHParam * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // alpha
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->alpha), &(rhs->alpha)))
  {
    return false;
  }
  // a
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->a), &(rhs->a)))
  {
    return false;
  }
  // theta
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->theta), &(rhs->theta)))
  {
    return false;
  }
  // d
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->d), &(rhs->d)))
  {
    return false;
  }
  // euler_angle
  if (lhs->euler_angle != rhs->euler_angle) {
    return false;
  }
  // mounting_angle
  if (lhs->mounting_angle != rhs->mounting_angle) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__RobotDHParam__copy(
  const tl_ros2_interface__msg__RobotDHParam * input,
  tl_ros2_interface__msg__RobotDHParam * output)
{
  if (!input || !output) {
    return false;
  }
  // alpha
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->alpha), &(output->alpha)))
  {
    return false;
  }
  // a
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->a), &(output->a)))
  {
    return false;
  }
  // theta
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->theta), &(output->theta)))
  {
    return false;
  }
  // d
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->d), &(output->d)))
  {
    return false;
  }
  // euler_angle
  output->euler_angle = input->euler_angle;
  // mounting_angle
  output->mounting_angle = input->mounting_angle;
  return true;
}

tl_ros2_interface__msg__RobotDHParam *
tl_ros2_interface__msg__RobotDHParam__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__RobotDHParam * msg = (tl_ros2_interface__msg__RobotDHParam *)allocator.allocate(sizeof(tl_ros2_interface__msg__RobotDHParam), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__RobotDHParam));
  bool success = tl_ros2_interface__msg__RobotDHParam__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__RobotDHParam__destroy(tl_ros2_interface__msg__RobotDHParam * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__RobotDHParam__Sequence__init(tl_ros2_interface__msg__RobotDHParam__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__RobotDHParam * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__RobotDHParam *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__RobotDHParam), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__RobotDHParam__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__RobotDHParam__fini(&data[i - 1]);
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
tl_ros2_interface__msg__RobotDHParam__Sequence__fini(tl_ros2_interface__msg__RobotDHParam__Sequence * array)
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
      tl_ros2_interface__msg__RobotDHParam__fini(&array->data[i]);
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

tl_ros2_interface__msg__RobotDHParam__Sequence *
tl_ros2_interface__msg__RobotDHParam__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__RobotDHParam__Sequence * array = (tl_ros2_interface__msg__RobotDHParam__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__RobotDHParam__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__RobotDHParam__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__RobotDHParam__Sequence__destroy(tl_ros2_interface__msg__RobotDHParam__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__RobotDHParam__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__RobotDHParam__Sequence__are_equal(const tl_ros2_interface__msg__RobotDHParam__Sequence * lhs, const tl_ros2_interface__msg__RobotDHParam__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__RobotDHParam__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__RobotDHParam__Sequence__copy(
  const tl_ros2_interface__msg__RobotDHParam__Sequence * input,
  tl_ros2_interface__msg__RobotDHParam__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__RobotDHParam);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__RobotDHParam * data =
      (tl_ros2_interface__msg__RobotDHParam *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__RobotDHParam__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__RobotDHParam__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__RobotDHParam__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
