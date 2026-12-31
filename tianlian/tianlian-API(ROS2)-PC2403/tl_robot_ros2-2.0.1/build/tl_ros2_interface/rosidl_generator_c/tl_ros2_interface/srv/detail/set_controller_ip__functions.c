// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:srv/SetControllerIP.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/srv/detail/set_controller_ip__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"

// Include directives for member types
// Member `name`
// Member `addr`
// Member `gateway`
// Member `dns`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__srv__SetControllerIP_Request__init(tl_ros2_interface__srv__SetControllerIP_Request * msg)
{
  if (!msg) {
    return false;
  }
  // name
  if (!rosidl_runtime_c__String__init(&msg->name)) {
    tl_ros2_interface__srv__SetControllerIP_Request__fini(msg);
    return false;
  }
  // addr
  if (!rosidl_runtime_c__String__init(&msg->addr)) {
    tl_ros2_interface__srv__SetControllerIP_Request__fini(msg);
    return false;
  }
  // gateway
  if (!rosidl_runtime_c__String__init(&msg->gateway)) {
    tl_ros2_interface__srv__SetControllerIP_Request__fini(msg);
    return false;
  }
  // dns
  if (!rosidl_runtime_c__String__init(&msg->dns)) {
    tl_ros2_interface__srv__SetControllerIP_Request__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__SetControllerIP_Request__fini(tl_ros2_interface__srv__SetControllerIP_Request * msg)
{
  if (!msg) {
    return;
  }
  // name
  rosidl_runtime_c__String__fini(&msg->name);
  // addr
  rosidl_runtime_c__String__fini(&msg->addr);
  // gateway
  rosidl_runtime_c__String__fini(&msg->gateway);
  // dns
  rosidl_runtime_c__String__fini(&msg->dns);
}

bool
tl_ros2_interface__srv__SetControllerIP_Request__are_equal(const tl_ros2_interface__srv__SetControllerIP_Request * lhs, const tl_ros2_interface__srv__SetControllerIP_Request * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // name
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->name), &(rhs->name)))
  {
    return false;
  }
  // addr
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->addr), &(rhs->addr)))
  {
    return false;
  }
  // gateway
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->gateway), &(rhs->gateway)))
  {
    return false;
  }
  // dns
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->dns), &(rhs->dns)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__srv__SetControllerIP_Request__copy(
  const tl_ros2_interface__srv__SetControllerIP_Request * input,
  tl_ros2_interface__srv__SetControllerIP_Request * output)
{
  if (!input || !output) {
    return false;
  }
  // name
  if (!rosidl_runtime_c__String__copy(
      &(input->name), &(output->name)))
  {
    return false;
  }
  // addr
  if (!rosidl_runtime_c__String__copy(
      &(input->addr), &(output->addr)))
  {
    return false;
  }
  // gateway
  if (!rosidl_runtime_c__String__copy(
      &(input->gateway), &(output->gateway)))
  {
    return false;
  }
  // dns
  if (!rosidl_runtime_c__String__copy(
      &(input->dns), &(output->dns)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__srv__SetControllerIP_Request *
tl_ros2_interface__srv__SetControllerIP_Request__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__SetControllerIP_Request * msg = (tl_ros2_interface__srv__SetControllerIP_Request *)allocator.allocate(sizeof(tl_ros2_interface__srv__SetControllerIP_Request), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__SetControllerIP_Request));
  bool success = tl_ros2_interface__srv__SetControllerIP_Request__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__SetControllerIP_Request__destroy(tl_ros2_interface__srv__SetControllerIP_Request * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__SetControllerIP_Request__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__SetControllerIP_Request__Sequence__init(tl_ros2_interface__srv__SetControllerIP_Request__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__SetControllerIP_Request * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__SetControllerIP_Request *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__SetControllerIP_Request), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__SetControllerIP_Request__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__SetControllerIP_Request__fini(&data[i - 1]);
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
tl_ros2_interface__srv__SetControllerIP_Request__Sequence__fini(tl_ros2_interface__srv__SetControllerIP_Request__Sequence * array)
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
      tl_ros2_interface__srv__SetControllerIP_Request__fini(&array->data[i]);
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

tl_ros2_interface__srv__SetControllerIP_Request__Sequence *
tl_ros2_interface__srv__SetControllerIP_Request__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__SetControllerIP_Request__Sequence * array = (tl_ros2_interface__srv__SetControllerIP_Request__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__SetControllerIP_Request__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__SetControllerIP_Request__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__SetControllerIP_Request__Sequence__destroy(tl_ros2_interface__srv__SetControllerIP_Request__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__SetControllerIP_Request__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__SetControllerIP_Request__Sequence__are_equal(const tl_ros2_interface__srv__SetControllerIP_Request__Sequence * lhs, const tl_ros2_interface__srv__SetControllerIP_Request__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__SetControllerIP_Request__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__SetControllerIP_Request__Sequence__copy(
  const tl_ros2_interface__srv__SetControllerIP_Request__Sequence * input,
  tl_ros2_interface__srv__SetControllerIP_Request__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__SetControllerIP_Request);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__SetControllerIP_Request * data =
      (tl_ros2_interface__srv__SetControllerIP_Request *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__SetControllerIP_Request__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__SetControllerIP_Request__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__SetControllerIP_Request__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}


// Include directives for member types
// Member `message`
// already included above
// #include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__srv__SetControllerIP_Response__init(tl_ros2_interface__srv__SetControllerIP_Response * msg)
{
  if (!msg) {
    return false;
  }
  // success
  // message
  if (!rosidl_runtime_c__String__init(&msg->message)) {
    tl_ros2_interface__srv__SetControllerIP_Response__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__srv__SetControllerIP_Response__fini(tl_ros2_interface__srv__SetControllerIP_Response * msg)
{
  if (!msg) {
    return;
  }
  // success
  // message
  rosidl_runtime_c__String__fini(&msg->message);
}

bool
tl_ros2_interface__srv__SetControllerIP_Response__are_equal(const tl_ros2_interface__srv__SetControllerIP_Response * lhs, const tl_ros2_interface__srv__SetControllerIP_Response * rhs)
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
  return true;
}

bool
tl_ros2_interface__srv__SetControllerIP_Response__copy(
  const tl_ros2_interface__srv__SetControllerIP_Response * input,
  tl_ros2_interface__srv__SetControllerIP_Response * output)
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
  return true;
}

tl_ros2_interface__srv__SetControllerIP_Response *
tl_ros2_interface__srv__SetControllerIP_Response__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__SetControllerIP_Response * msg = (tl_ros2_interface__srv__SetControllerIP_Response *)allocator.allocate(sizeof(tl_ros2_interface__srv__SetControllerIP_Response), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__srv__SetControllerIP_Response));
  bool success = tl_ros2_interface__srv__SetControllerIP_Response__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__srv__SetControllerIP_Response__destroy(tl_ros2_interface__srv__SetControllerIP_Response * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__srv__SetControllerIP_Response__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__srv__SetControllerIP_Response__Sequence__init(tl_ros2_interface__srv__SetControllerIP_Response__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__SetControllerIP_Response * data = NULL;

  if (size) {
    data = (tl_ros2_interface__srv__SetControllerIP_Response *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__srv__SetControllerIP_Response), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__srv__SetControllerIP_Response__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__srv__SetControllerIP_Response__fini(&data[i - 1]);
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
tl_ros2_interface__srv__SetControllerIP_Response__Sequence__fini(tl_ros2_interface__srv__SetControllerIP_Response__Sequence * array)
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
      tl_ros2_interface__srv__SetControllerIP_Response__fini(&array->data[i]);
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

tl_ros2_interface__srv__SetControllerIP_Response__Sequence *
tl_ros2_interface__srv__SetControllerIP_Response__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__srv__SetControllerIP_Response__Sequence * array = (tl_ros2_interface__srv__SetControllerIP_Response__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__srv__SetControllerIP_Response__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__srv__SetControllerIP_Response__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__srv__SetControllerIP_Response__Sequence__destroy(tl_ros2_interface__srv__SetControllerIP_Response__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__srv__SetControllerIP_Response__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__srv__SetControllerIP_Response__Sequence__are_equal(const tl_ros2_interface__srv__SetControllerIP_Response__Sequence * lhs, const tl_ros2_interface__srv__SetControllerIP_Response__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__srv__SetControllerIP_Response__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__srv__SetControllerIP_Response__Sequence__copy(
  const tl_ros2_interface__srv__SetControllerIP_Response__Sequence * input,
  tl_ros2_interface__srv__SetControllerIP_Response__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__srv__SetControllerIP_Response);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__srv__SetControllerIP_Response * data =
      (tl_ros2_interface__srv__SetControllerIP_Response *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__srv__SetControllerIP_Response__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__srv__SetControllerIP_Response__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__srv__SetControllerIP_Response__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
