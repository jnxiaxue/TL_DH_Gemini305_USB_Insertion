// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/ModbusRTUParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/modbus_rtu_param__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


// Include directives for member types
// Member `check_bit`
#include "rosidl_runtime_c/string_functions.h"

bool
tl_ros2_interface__msg__ModbusRTUParam__init(tl_ros2_interface__msg__ModbusRTUParam * msg)
{
  if (!msg) {
    return false;
  }
  // slave_id
  // port
  // baudrate
  // data_bit
  // stop_bit
  // check_bit
  if (!rosidl_runtime_c__String__init(&msg->check_bit)) {
    tl_ros2_interface__msg__ModbusRTUParam__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__msg__ModbusRTUParam__fini(tl_ros2_interface__msg__ModbusRTUParam * msg)
{
  if (!msg) {
    return;
  }
  // slave_id
  // port
  // baudrate
  // data_bit
  // stop_bit
  // check_bit
  rosidl_runtime_c__String__fini(&msg->check_bit);
}

bool
tl_ros2_interface__msg__ModbusRTUParam__are_equal(const tl_ros2_interface__msg__ModbusRTUParam * lhs, const tl_ros2_interface__msg__ModbusRTUParam * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // slave_id
  if (lhs->slave_id != rhs->slave_id) {
    return false;
  }
  // port
  if (lhs->port != rhs->port) {
    return false;
  }
  // baudrate
  if (lhs->baudrate != rhs->baudrate) {
    return false;
  }
  // data_bit
  if (lhs->data_bit != rhs->data_bit) {
    return false;
  }
  // stop_bit
  if (lhs->stop_bit != rhs->stop_bit) {
    return false;
  }
  // check_bit
  if (!rosidl_runtime_c__String__are_equal(
      &(lhs->check_bit), &(rhs->check_bit)))
  {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__ModbusRTUParam__copy(
  const tl_ros2_interface__msg__ModbusRTUParam * input,
  tl_ros2_interface__msg__ModbusRTUParam * output)
{
  if (!input || !output) {
    return false;
  }
  // slave_id
  output->slave_id = input->slave_id;
  // port
  output->port = input->port;
  // baudrate
  output->baudrate = input->baudrate;
  // data_bit
  output->data_bit = input->data_bit;
  // stop_bit
  output->stop_bit = input->stop_bit;
  // check_bit
  if (!rosidl_runtime_c__String__copy(
      &(input->check_bit), &(output->check_bit)))
  {
    return false;
  }
  return true;
}

tl_ros2_interface__msg__ModbusRTUParam *
tl_ros2_interface__msg__ModbusRTUParam__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ModbusRTUParam * msg = (tl_ros2_interface__msg__ModbusRTUParam *)allocator.allocate(sizeof(tl_ros2_interface__msg__ModbusRTUParam), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__ModbusRTUParam));
  bool success = tl_ros2_interface__msg__ModbusRTUParam__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__ModbusRTUParam__destroy(tl_ros2_interface__msg__ModbusRTUParam * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__ModbusRTUParam__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__ModbusRTUParam__Sequence__init(tl_ros2_interface__msg__ModbusRTUParam__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ModbusRTUParam * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__ModbusRTUParam *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__ModbusRTUParam), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__ModbusRTUParam__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__ModbusRTUParam__fini(&data[i - 1]);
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
tl_ros2_interface__msg__ModbusRTUParam__Sequence__fini(tl_ros2_interface__msg__ModbusRTUParam__Sequence * array)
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
      tl_ros2_interface__msg__ModbusRTUParam__fini(&array->data[i]);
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

tl_ros2_interface__msg__ModbusRTUParam__Sequence *
tl_ros2_interface__msg__ModbusRTUParam__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__ModbusRTUParam__Sequence * array = (tl_ros2_interface__msg__ModbusRTUParam__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__ModbusRTUParam__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__ModbusRTUParam__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__ModbusRTUParam__Sequence__destroy(tl_ros2_interface__msg__ModbusRTUParam__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__ModbusRTUParam__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__ModbusRTUParam__Sequence__are_equal(const tl_ros2_interface__msg__ModbusRTUParam__Sequence * lhs, const tl_ros2_interface__msg__ModbusRTUParam__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__ModbusRTUParam__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__ModbusRTUParam__Sequence__copy(
  const tl_ros2_interface__msg__ModbusRTUParam__Sequence * input,
  tl_ros2_interface__msg__ModbusRTUParam__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__ModbusRTUParam);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__ModbusRTUParam * data =
      (tl_ros2_interface__msg__ModbusRTUParam *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__ModbusRTUParam__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__ModbusRTUParam__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__ModbusRTUParam__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
