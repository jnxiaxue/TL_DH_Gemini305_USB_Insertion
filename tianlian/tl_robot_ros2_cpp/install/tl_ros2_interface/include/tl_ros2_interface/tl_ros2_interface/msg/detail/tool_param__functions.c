// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/ToolParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/tool_param__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


bool
tl_ros2_interface__msg__ToolParam__init(tl_ros2_interface__msg__ToolParam * msg)
{
  if (!msg) {
    return false;
  }
  // x
  // y
  // z
  // a
  // b
  // c
  // payload_mass
  // payload_inertia
  // payload_mass_center_x
  // payload_mass_center_y
  // payload_mass_center_z
  return true;
}

void
tl_ros2_interface__msg__ToolParam__fini(tl_ros2_interface__msg__ToolParam * msg)
{
  if (!msg) {
    return;
  }
  // x
  // y
  // z
  // a
  // b
  // c
  // payload_mass
  // payload_inertia
  // payload_mass_center_x
  // payload_mass_center_y
  // payload_mass_center_z
}

bool
tl_ros2_interface__msg__ToolParam__are_equal(const tl_ros2_interface__msg__ToolParam * lhs, const tl_ros2_interface__msg__ToolParam * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // x
  if (lhs->x != rhs->x) {
    return false;
  }
  // y
  if (lhs->y != rhs->y) {
    return false;
  }
  // z
  if (lhs->z != rhs->z) {
    return false;
  }
  // a
  if (lhs->a != rhs->a) {
    return false;
  }
  // b
  if (lhs->b != rhs->b) {
    return false;
  }
  // c
  if (lhs->c != rhs->c) {
    return false;
  }
  // payload_mass
  if (lhs->payload_mass != rhs->payload_mass) {
    return false;
  }
  // payload_inertia
  if (lhs->payload_inertia != rhs->payload_inertia) {
    return false;
  }
  // payload_mass_center_x
  if (lhs->payload_mass_center_x != rhs->payload_mass_center_x) {
    return false;
  }
  // payload_mass_center_y
  if (lhs->payload_mass_center_y != rhs->payload_mass_center_y) {
    return false;
  }
  // payload_mass_center_z
  if (lhs->payload_mass_center_z != rhs->payload_mass_center_z) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__ToolParam__copy(
  const tl_ros2_interface__msg__ToolParam * input,
  tl_ros2_interface__msg__ToolParam * output)
{
  if (!input || !output) {
    return false;
  }
  // x
  output->x = input->x;
  // y
  output->y = input->y;
  // z
  output->z = input->z;
  // a
  output->a = input->a;
  // b
  output->b = input->b;
  // c
  output->c = input->c;
  // payload_mass
  output->payload_mass = input->payload_mass;
  // payload_inertia
  output->payload_inertia = input->payload_inertia;
  // payload_mass_center_x
  output->payload_mass_center_x = input->payload_mass_center_x;
  // payload_mass_center_y
  output->payload_mass_center_y = input->payload_mass_center_y;
  // payload_mass_center_z
  output->payload_mass_center_z = input->payload_mass_center_z;
  return true;
}

tl_ros2_interface__msg__ToolParam *
tl_ros2_interface__msg__ToolParam__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ToolParam * msg = (tl_ros2_interface__msg__ToolParam *)allocator.allocate(sizeof(tl_ros2_interface__msg__ToolParam), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__ToolParam));
  bool success = tl_ros2_interface__msg__ToolParam__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__ToolParam__destroy(tl_ros2_interface__msg__ToolParam * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__ToolParam__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__ToolParam__Sequence__init(tl_ros2_interface__msg__ToolParam__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ToolParam * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__ToolParam *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__ToolParam), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__ToolParam__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__ToolParam__fini(&data[i - 1]);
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
tl_ros2_interface__msg__ToolParam__Sequence__fini(tl_ros2_interface__msg__ToolParam__Sequence * array)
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
      tl_ros2_interface__msg__ToolParam__fini(&array->data[i]);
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

tl_ros2_interface__msg__ToolParam__Sequence *
tl_ros2_interface__msg__ToolParam__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ToolParam__Sequence * array = (tl_ros2_interface__msg__ToolParam__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__ToolParam__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__ToolParam__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__ToolParam__Sequence__destroy(tl_ros2_interface__msg__ToolParam__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__ToolParam__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__ToolParam__Sequence__are_equal(const tl_ros2_interface__msg__ToolParam__Sequence * lhs, const tl_ros2_interface__msg__ToolParam__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__ToolParam__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__ToolParam__Sequence__copy(
  const tl_ros2_interface__msg__ToolParam__Sequence * input,
  tl_ros2_interface__msg__ToolParam__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__ToolParam);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__ToolParam * data =
      (tl_ros2_interface__msg__ToolParam *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__ToolParam__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__ToolParam__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__ToolParam__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
