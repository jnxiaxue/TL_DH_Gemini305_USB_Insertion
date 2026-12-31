// generated from rosidl_generator_c/resource/idl__functions.c.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice
#include "tl_ros2_interface/msg/detail/robot_joint_param__functions.h"

#include <assert.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>

#include "rcutils/allocator.h"


bool
tl_ros2_interface__msg__RobotJointParam__init(tl_ros2_interface__msg__RobotJointParam * msg)
{
  if (!msg) {
    return false;
  }
  // reduction_ratio
  // encoder_resolution
  // pos_sw_limit
  // neg_sw_limit
  // rated_rot_speed
  // rated_derot_speed
  // max_rot_speed
  // max_derot_speed
  // rated_vel
  // rated_devel
  // max_acc
  // max_dec
  // direction
  return true;
}

void
tl_ros2_interface__msg__RobotJointParam__fini(tl_ros2_interface__msg__RobotJointParam * msg)
{
  if (!msg) {
    return;
  }
  // reduction_ratio
  // encoder_resolution
  // pos_sw_limit
  // neg_sw_limit
  // rated_rot_speed
  // rated_derot_speed
  // max_rot_speed
  // max_derot_speed
  // rated_vel
  // rated_devel
  // max_acc
  // max_dec
  // direction
}

bool
tl_ros2_interface__msg__RobotJointParam__are_equal(const tl_ros2_interface__msg__RobotJointParam * lhs, const tl_ros2_interface__msg__RobotJointParam * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // reduction_ratio
  if (lhs->reduction_ratio != rhs->reduction_ratio) {
    return false;
  }
  // encoder_resolution
  if (lhs->encoder_resolution != rhs->encoder_resolution) {
    return false;
  }
  // pos_sw_limit
  if (lhs->pos_sw_limit != rhs->pos_sw_limit) {
    return false;
  }
  // neg_sw_limit
  if (lhs->neg_sw_limit != rhs->neg_sw_limit) {
    return false;
  }
  // rated_rot_speed
  if (lhs->rated_rot_speed != rhs->rated_rot_speed) {
    return false;
  }
  // rated_derot_speed
  if (lhs->rated_derot_speed != rhs->rated_derot_speed) {
    return false;
  }
  // max_rot_speed
  if (lhs->max_rot_speed != rhs->max_rot_speed) {
    return false;
  }
  // max_derot_speed
  if (lhs->max_derot_speed != rhs->max_derot_speed) {
    return false;
  }
  // rated_vel
  if (lhs->rated_vel != rhs->rated_vel) {
    return false;
  }
  // rated_devel
  if (lhs->rated_devel != rhs->rated_devel) {
    return false;
  }
  // max_acc
  if (lhs->max_acc != rhs->max_acc) {
    return false;
  }
  // max_dec
  if (lhs->max_dec != rhs->max_dec) {
    return false;
  }
  // direction
  if (lhs->direction != rhs->direction) {
    return false;
  }
  return true;
}

bool
tl_ros2_interface__msg__RobotJointParam__copy(
  const tl_ros2_interface__msg__RobotJointParam * input,
  tl_ros2_interface__msg__RobotJointParam * output)
{
  if (!input || !output) {
    return false;
  }
  // reduction_ratio
  output->reduction_ratio = input->reduction_ratio;
  // encoder_resolution
  output->encoder_resolution = input->encoder_resolution;
  // pos_sw_limit
  output->pos_sw_limit = input->pos_sw_limit;
  // neg_sw_limit
  output->neg_sw_limit = input->neg_sw_limit;
  // rated_rot_speed
  output->rated_rot_speed = input->rated_rot_speed;
  // rated_derot_speed
  output->rated_derot_speed = input->rated_derot_speed;
  // max_rot_speed
  output->max_rot_speed = input->max_rot_speed;
  // max_derot_speed
  output->max_derot_speed = input->max_derot_speed;
  // rated_vel
  output->rated_vel = input->rated_vel;
  // rated_devel
  output->rated_devel = input->rated_devel;
  // max_acc
  output->max_acc = input->max_acc;
  // max_dec
  output->max_dec = input->max_dec;
  // direction
  output->direction = input->direction;
  return true;
}

tl_ros2_interface__msg__RobotJointParam *
tl_ros2_interface__msg__RobotJointParam__create()
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__RobotJointParam * msg = (tl_ros2_interface__msg__RobotJointParam *)allocator.allocate(sizeof(tl_ros2_interface__msg__RobotJointParam), allocator.state);
  if (!msg) {
    return NULL;
  }
  memset(msg, 0, sizeof(tl_ros2_interface__msg__RobotJointParam));
  bool success = tl_ros2_interface__msg__RobotJointParam__init(msg);
  if (!success) {
    allocator.deallocate(msg, allocator.state);
    return NULL;
  }
  return msg;
}

void
tl_ros2_interface__msg__RobotJointParam__destroy(tl_ros2_interface__msg__RobotJointParam * msg)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (msg) {
    tl_ros2_interface__msg__RobotJointParam__fini(msg);
  }
  allocator.deallocate(msg, allocator.state);
}


bool
tl_ros2_interface__msg__RobotJointParam__Sequence__init(tl_ros2_interface__msg__RobotJointParam__Sequence * array, size_t size)
{
  if (!array) {
    return false;
  }
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__RobotJointParam * data = NULL;

  if (size) {
    data = (tl_ros2_interface__msg__RobotJointParam *)allocator.zero_allocate(size, sizeof(tl_ros2_interface__msg__RobotJointParam), allocator.state);
    if (!data) {
      return false;
    }
    // initialize all array elements
    size_t i;
    for (i = 0; i < size; ++i) {
      bool success = tl_ros2_interface__msg__RobotJointParam__init(&data[i]);
      if (!success) {
        break;
      }
    }
    if (i < size) {
      // if initialization failed finalize the already initialized array elements
      for (; i > 0; --i) {
        tl_ros2_interface__msg__RobotJointParam__fini(&data[i - 1]);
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
tl_ros2_interface__msg__RobotJointParam__Sequence__fini(tl_ros2_interface__msg__RobotJointParam__Sequence * array)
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
      tl_ros2_interface__msg__RobotJointParam__fini(&array->data[i]);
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

tl_ros2_interface__msg__RobotJointParam__Sequence *
tl_ros2_interface__msg__RobotJointParam__Sequence__create(size_t size)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  tl_ros2_interface__msg__RobotJointParam__Sequence * array = (tl_ros2_interface__msg__RobotJointParam__Sequence *)allocator.allocate(sizeof(tl_ros2_interface__msg__RobotJointParam__Sequence), allocator.state);
  if (!array) {
    return NULL;
  }
  bool success = tl_ros2_interface__msg__RobotJointParam__Sequence__init(array, size);
  if (!success) {
    allocator.deallocate(array, allocator.state);
    return NULL;
  }
  return array;
}

void
tl_ros2_interface__msg__RobotJointParam__Sequence__destroy(tl_ros2_interface__msg__RobotJointParam__Sequence * array)
{
  rcutils_allocator_t allocator = rcutils_get_default_allocator();
  if (array) {
    tl_ros2_interface__msg__RobotJointParam__Sequence__fini(array);
  }
  allocator.deallocate(array, allocator.state);
}

bool
tl_ros2_interface__msg__RobotJointParam__Sequence__are_equal(const tl_ros2_interface__msg__RobotJointParam__Sequence * lhs, const tl_ros2_interface__msg__RobotJointParam__Sequence * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  if (lhs->size != rhs->size) {
    return false;
  }
  for (size_t i = 0; i < lhs->size; ++i) {
    if (!tl_ros2_interface__msg__RobotJointParam__are_equal(&(lhs->data[i]), &(rhs->data[i]))) {
      return false;
    }
  }
  return true;
}

bool
tl_ros2_interface__msg__RobotJointParam__Sequence__copy(
  const tl_ros2_interface__msg__RobotJointParam__Sequence * input,
  tl_ros2_interface__msg__RobotJointParam__Sequence * output)
{
  if (!input || !output) {
    return false;
  }
  if (output->capacity < input->size) {
    const size_t allocation_size =
      input->size * sizeof(tl_ros2_interface__msg__RobotJointParam);
    rcutils_allocator_t allocator = rcutils_get_default_allocator();
    tl_ros2_interface__msg__RobotJointParam * data =
      (tl_ros2_interface__msg__RobotJointParam *)allocator.reallocate(
      output->data, allocation_size, allocator.state);
    if (!data) {
      return false;
    }
    // If reallocation succeeded, memory may or may not have been moved
    // to fulfill the allocation request, invalidating output->data.
    output->data = data;
    for (size_t i = output->capacity; i < input->size; ++i) {
      if (!tl_ros2_interface__msg__RobotJointParam__init(&output->data[i])) {
        // If initialization of any new item fails, roll back
        // all previously initialized items. Existing items
        // in output are to be left unmodified.
        for (; i-- > output->capacity; ) {
          tl_ros2_interface__msg__RobotJointParam__fini(&output->data[i]);
        }
        return false;
      }
    }
    output->capacity = input->size;
  }
  output->size = input->size;
  for (size_t i = 0; i < input->size; ++i) {
    if (!tl_ros2_interface__msg__RobotJointParam__copy(
        &(input->data[i]), &(output->data[i])))
    {
      return false;
    }
  }
  return true;
}
