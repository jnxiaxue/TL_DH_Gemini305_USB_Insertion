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
// Member `sp`
// Member `tl`
#include "rosidl_runtime_c/primitives_sequence_functions.h"

bool
tl_ros2_interface__msg__RobotDHParam__init(tl_ros2_interface__msg__RobotDHParam * msg)
{
  if (!msg) {
    return false;
  }
  // l1
  // l2
  // l3
  // l4
  // l5
  // l6
  // l7
  // l8
  // l9
  // l10
  // l11
  // l12
  // l13
  // l14
  // l15
  // l16
  // l17
  // l18
  // l19
  // l20
  // couple_coe_1_2
  // couple_coe_2_3
  // couple_coe_3_2
  // couple_coe_3_4
  // couple_coe_4_5
  // couple_coe_4_6
  // couple_coe_5_6
  // dynamic_limit_max
  // dynamic_limit_min
  // pitch
  // sliding_lead_value
  // uplift_lead_value
  // spray_distance
  // three_axis_direction
  // five_axis_direction
  // two_axis_convertion_ratio
  // three_axis_convertion_ratio
  // amplification_ratio
  // convertion_ratio_x
  // convertion_ratio_y
  // convertion_ratio_z
  // convertion_ratio_j1
  // convertion_ratio_j2
  // convertion_ratio_j3
  // upside_down
  // pc
  // sp
  if (!rosidl_runtime_c__double__Sequence__init(&msg->sp, 0)) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
    return false;
  }
  // tl
  if (!rosidl_runtime_c__double__Sequence__init(&msg->tl, 0)) {
    tl_ros2_interface__msg__RobotDHParam__fini(msg);
    return false;
  }
  return true;
}

void
tl_ros2_interface__msg__RobotDHParam__fini(tl_ros2_interface__msg__RobotDHParam * msg)
{
  if (!msg) {
    return;
  }
  // l1
  // l2
  // l3
  // l4
  // l5
  // l6
  // l7
  // l8
  // l9
  // l10
  // l11
  // l12
  // l13
  // l14
  // l15
  // l16
  // l17
  // l18
  // l19
  // l20
  // couple_coe_1_2
  // couple_coe_2_3
  // couple_coe_3_2
  // couple_coe_3_4
  // couple_coe_4_5
  // couple_coe_4_6
  // couple_coe_5_6
  // dynamic_limit_max
  // dynamic_limit_min
  // pitch
  // sliding_lead_value
  // uplift_lead_value
  // spray_distance
  // three_axis_direction
  // five_axis_direction
  // two_axis_convertion_ratio
  // three_axis_convertion_ratio
  // amplification_ratio
  // convertion_ratio_x
  // convertion_ratio_y
  // convertion_ratio_z
  // convertion_ratio_j1
  // convertion_ratio_j2
  // convertion_ratio_j3
  // upside_down
  // pc
  // sp
  rosidl_runtime_c__double__Sequence__fini(&msg->sp);
  // tl
  rosidl_runtime_c__double__Sequence__fini(&msg->tl);
}

bool
tl_ros2_interface__msg__RobotDHParam__are_equal(const tl_ros2_interface__msg__RobotDHParam * lhs, const tl_ros2_interface__msg__RobotDHParam * rhs)
{
  if (!lhs || !rhs) {
    return false;
  }
  // l1
  if (lhs->l1 != rhs->l1) {
    return false;
  }
  // l2
  if (lhs->l2 != rhs->l2) {
    return false;
  }
  // l3
  if (lhs->l3 != rhs->l3) {
    return false;
  }
  // l4
  if (lhs->l4 != rhs->l4) {
    return false;
  }
  // l5
  if (lhs->l5 != rhs->l5) {
    return false;
  }
  // l6
  if (lhs->l6 != rhs->l6) {
    return false;
  }
  // l7
  if (lhs->l7 != rhs->l7) {
    return false;
  }
  // l8
  if (lhs->l8 != rhs->l8) {
    return false;
  }
  // l9
  if (lhs->l9 != rhs->l9) {
    return false;
  }
  // l10
  if (lhs->l10 != rhs->l10) {
    return false;
  }
  // l11
  if (lhs->l11 != rhs->l11) {
    return false;
  }
  // l12
  if (lhs->l12 != rhs->l12) {
    return false;
  }
  // l13
  if (lhs->l13 != rhs->l13) {
    return false;
  }
  // l14
  if (lhs->l14 != rhs->l14) {
    return false;
  }
  // l15
  if (lhs->l15 != rhs->l15) {
    return false;
  }
  // l16
  if (lhs->l16 != rhs->l16) {
    return false;
  }
  // l17
  if (lhs->l17 != rhs->l17) {
    return false;
  }
  // l18
  if (lhs->l18 != rhs->l18) {
    return false;
  }
  // l19
  if (lhs->l19 != rhs->l19) {
    return false;
  }
  // l20
  if (lhs->l20 != rhs->l20) {
    return false;
  }
  // couple_coe_1_2
  if (lhs->couple_coe_1_2 != rhs->couple_coe_1_2) {
    return false;
  }
  // couple_coe_2_3
  if (lhs->couple_coe_2_3 != rhs->couple_coe_2_3) {
    return false;
  }
  // couple_coe_3_2
  if (lhs->couple_coe_3_2 != rhs->couple_coe_3_2) {
    return false;
  }
  // couple_coe_3_4
  if (lhs->couple_coe_3_4 != rhs->couple_coe_3_4) {
    return false;
  }
  // couple_coe_4_5
  if (lhs->couple_coe_4_5 != rhs->couple_coe_4_5) {
    return false;
  }
  // couple_coe_4_6
  if (lhs->couple_coe_4_6 != rhs->couple_coe_4_6) {
    return false;
  }
  // couple_coe_5_6
  if (lhs->couple_coe_5_6 != rhs->couple_coe_5_6) {
    return false;
  }
  // dynamic_limit_max
  if (lhs->dynamic_limit_max != rhs->dynamic_limit_max) {
    return false;
  }
  // dynamic_limit_min
  if (lhs->dynamic_limit_min != rhs->dynamic_limit_min) {
    return false;
  }
  // pitch
  if (lhs->pitch != rhs->pitch) {
    return false;
  }
  // sliding_lead_value
  if (lhs->sliding_lead_value != rhs->sliding_lead_value) {
    return false;
  }
  // uplift_lead_value
  if (lhs->uplift_lead_value != rhs->uplift_lead_value) {
    return false;
  }
  // spray_distance
  if (lhs->spray_distance != rhs->spray_distance) {
    return false;
  }
  // three_axis_direction
  if (lhs->three_axis_direction != rhs->three_axis_direction) {
    return false;
  }
  // five_axis_direction
  if (lhs->five_axis_direction != rhs->five_axis_direction) {
    return false;
  }
  // two_axis_convertion_ratio
  if (lhs->two_axis_convertion_ratio != rhs->two_axis_convertion_ratio) {
    return false;
  }
  // three_axis_convertion_ratio
  if (lhs->three_axis_convertion_ratio != rhs->three_axis_convertion_ratio) {
    return false;
  }
  // amplification_ratio
  if (lhs->amplification_ratio != rhs->amplification_ratio) {
    return false;
  }
  // convertion_ratio_x
  if (lhs->convertion_ratio_x != rhs->convertion_ratio_x) {
    return false;
  }
  // convertion_ratio_y
  if (lhs->convertion_ratio_y != rhs->convertion_ratio_y) {
    return false;
  }
  // convertion_ratio_z
  if (lhs->convertion_ratio_z != rhs->convertion_ratio_z) {
    return false;
  }
  // convertion_ratio_j1
  if (lhs->convertion_ratio_j1 != rhs->convertion_ratio_j1) {
    return false;
  }
  // convertion_ratio_j2
  if (lhs->convertion_ratio_j2 != rhs->convertion_ratio_j2) {
    return false;
  }
  // convertion_ratio_j3
  if (lhs->convertion_ratio_j3 != rhs->convertion_ratio_j3) {
    return false;
  }
  // upside_down
  if (lhs->upside_down != rhs->upside_down) {
    return false;
  }
  // pc
  if (lhs->pc != rhs->pc) {
    return false;
  }
  // sp
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->sp), &(rhs->sp)))
  {
    return false;
  }
  // tl
  if (!rosidl_runtime_c__double__Sequence__are_equal(
      &(lhs->tl), &(rhs->tl)))
  {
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
  // l1
  output->l1 = input->l1;
  // l2
  output->l2 = input->l2;
  // l3
  output->l3 = input->l3;
  // l4
  output->l4 = input->l4;
  // l5
  output->l5 = input->l5;
  // l6
  output->l6 = input->l6;
  // l7
  output->l7 = input->l7;
  // l8
  output->l8 = input->l8;
  // l9
  output->l9 = input->l9;
  // l10
  output->l10 = input->l10;
  // l11
  output->l11 = input->l11;
  // l12
  output->l12 = input->l12;
  // l13
  output->l13 = input->l13;
  // l14
  output->l14 = input->l14;
  // l15
  output->l15 = input->l15;
  // l16
  output->l16 = input->l16;
  // l17
  output->l17 = input->l17;
  // l18
  output->l18 = input->l18;
  // l19
  output->l19 = input->l19;
  // l20
  output->l20 = input->l20;
  // couple_coe_1_2
  output->couple_coe_1_2 = input->couple_coe_1_2;
  // couple_coe_2_3
  output->couple_coe_2_3 = input->couple_coe_2_3;
  // couple_coe_3_2
  output->couple_coe_3_2 = input->couple_coe_3_2;
  // couple_coe_3_4
  output->couple_coe_3_4 = input->couple_coe_3_4;
  // couple_coe_4_5
  output->couple_coe_4_5 = input->couple_coe_4_5;
  // couple_coe_4_6
  output->couple_coe_4_6 = input->couple_coe_4_6;
  // couple_coe_5_6
  output->couple_coe_5_6 = input->couple_coe_5_6;
  // dynamic_limit_max
  output->dynamic_limit_max = input->dynamic_limit_max;
  // dynamic_limit_min
  output->dynamic_limit_min = input->dynamic_limit_min;
  // pitch
  output->pitch = input->pitch;
  // sliding_lead_value
  output->sliding_lead_value = input->sliding_lead_value;
  // uplift_lead_value
  output->uplift_lead_value = input->uplift_lead_value;
  // spray_distance
  output->spray_distance = input->spray_distance;
  // three_axis_direction
  output->three_axis_direction = input->three_axis_direction;
  // five_axis_direction
  output->five_axis_direction = input->five_axis_direction;
  // two_axis_convertion_ratio
  output->two_axis_convertion_ratio = input->two_axis_convertion_ratio;
  // three_axis_convertion_ratio
  output->three_axis_convertion_ratio = input->three_axis_convertion_ratio;
  // amplification_ratio
  output->amplification_ratio = input->amplification_ratio;
  // convertion_ratio_x
  output->convertion_ratio_x = input->convertion_ratio_x;
  // convertion_ratio_y
  output->convertion_ratio_y = input->convertion_ratio_y;
  // convertion_ratio_z
  output->convertion_ratio_z = input->convertion_ratio_z;
  // convertion_ratio_j1
  output->convertion_ratio_j1 = input->convertion_ratio_j1;
  // convertion_ratio_j2
  output->convertion_ratio_j2 = input->convertion_ratio_j2;
  // convertion_ratio_j3
  output->convertion_ratio_j3 = input->convertion_ratio_j3;
  // upside_down
  output->upside_down = input->upside_down;
  // pc
  output->pc = input->pc;
  // sp
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->sp), &(output->sp)))
  {
    return false;
  }
  // tl
  if (!rosidl_runtime_c__double__Sequence__copy(
      &(input->tl), &(output->tl)))
  {
    return false;
  }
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
