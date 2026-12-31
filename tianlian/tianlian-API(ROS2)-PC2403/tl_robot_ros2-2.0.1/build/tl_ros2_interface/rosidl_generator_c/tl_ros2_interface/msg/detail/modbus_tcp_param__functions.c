// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/ModbusTCPParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/modbus_tcp_param__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `ip`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__msg__ModbusTCPParam__init(tl_ros2_interface__msg__ModbusTCPParam * msg)
{
  if (!msg) {
    return false;
  }
  // ip
  if (!rosidl_runtime_c__String__init(&msg->ip)) {
    tl_ros2_interface__msg__ModbusTCPParam__fini(msg);
    return false;
  }
  // port
  return true;
}

void
tl_ros2_interface__msg__ModbusTCPParam__fini(tl_ros2_interface__msg__ModbusTCPParam * msg)
{
  if (!msg) {
    return;
  }
  // ip
  rosidl_runtime_c__String__fini(&msg->ip);
  // port
}

bool
tl_ros2_interface__msg__ModbusTCPParam__are_equal(const tl_ros2_interface__msg__ModbusTCPParam * lhs, const tl_ros2_interface__msg__ModbusTCPParam * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // ip
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->ip), &(rhs->ip)))
  {
    return false;
  }
  // port
  if (lhs->port != rhs->port) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__ModbusTCPParam__copy(
  const tl_ros2_interface__msg__ModbusTCPParam * input,
  tl_ros2_interface__msg__ModbusTCPParam * output)
{
  if (!input || !output) {
    return false;
  }
  // ip
  if (!rosidl_runtime_c__String__copy(
      &(input->ip), &(output->ip)))
  {
    return false;
  }
  // port
  output->port = input->port;
  return true;
}

tl_ros2_interface__msg__ModbusTCPParam *
tl_ros2_interface__msg__ModbusTCPParam__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ModbusTCPParam * msg = (tl_ros2_interface__msg__ModbusTCPParam *)allocator.allocate(sizeof(tl_ros2_interface__msg__ModbusTCPParam), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__ModbusTCPParam));
  bool success = tl_ros2_interface__msg__ModbusTCPParam__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__ModbusTCPParam__destroy(tl_ros2_interface__msg__ModbusTCPParam * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__ModbusTCPParam__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__ModbusTCPParam__Sequence__init(tl_ros2_interface__msg__ModbusTCPParam__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ModbusTCPParam * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__ModbusTCPParam *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__ModbusTCPParam), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__ModbusTCPParam__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__ModbusTCPParam__fini(&data[i - 1]);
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
tl_ros2_interface__msg__ModbusTCPParam__Sequence__fini(tl_ros2_interface__msg__ModbusTCPParam__Sequence * array)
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
      tl_ros2_interface__msg__ModbusTCPParam__fini(&array->data[i]);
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

tl_ros2_interface__msg__ModbusTCPParam__Sequence *
tl_ros2_interface__msg__ModbusTCPParam__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ModbusTCPParam__Sequence * array = (tl_ros2_interface__msg__ModbusTCPParam__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__ModbusTCPParam__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__ModbusTCPParam__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__ModbusTCPParam__Sequence__destroy(tl_ros2_interface__msg__ModbusTCPParam__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__ModbusTCPParam__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__ModbusTCPParam__Sequence__are_equal(const tl_ros2_interface__msg__ModbusTCPParam__Sequence * lhs, const tl_ros2_interface__msg__ModbusTCPParam__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__ModbusTCPParam__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__ModbusTCPParam__Sequence__copy(
  const tl_ros2_interface__msg__ModbusTCPParam__Sequence * input,
  tl_ros2_interface__msg__ModbusTCPParam__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__ModbusTCPParam);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__ModbusTCPParam * data =
      (tl_ros2_interface__msg__ModbusTCPParam *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__ModbusTCPParam__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__ModbusTCPParam__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__ModbusTCPParam__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
