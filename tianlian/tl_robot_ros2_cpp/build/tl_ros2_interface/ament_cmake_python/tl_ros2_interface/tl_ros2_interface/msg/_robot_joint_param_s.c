// generated from rosidl_generator_py/resource/_idl_support.c.em
// with input from tl_ros2_interface:msg/RobotJointParam.idl
// generated code does not contain a copyright notice
#define NPY_NO_DEPRECATED_API NPY_1_7_API_VERSION
#include <Python.h>
#include <stdbool.h>
#ifndef _WIN32
# pragma GCC diagnostic push
# pragma GCC diagnostic ignored "-Wunused-function"
#endif
#include "numpy/ndarrayobject.h"
#ifndef _WIN32
# pragma GCC diagnostic pop
#endif
#include "rosidl_runtime_c/visibility_control.h"
#include "tl_ros2_interface/msg/detail/robot_joint_param__struct.h"
#include "tl_ros2_interface/msg/detail/robot_joint_param__functions.h"


ROSIDL_GENERATOR_C_EXPORT
bool tl_ros2_interface__msg__robot_joint_param__convert_from_py(PyObject * _pymsg, void * _ros_message)
{
  // check that the passed message is of the expected Python class
  {
    char full_classname_dest[57];
    {
      char * class_name = NULL;
      char * module_name = NULL;
      {
        PyObject * class_attr = PyObject_GetAttrString(_pymsg, "__class__");
        if (class_attr) {
          PyObject * name_attr = PyObject_GetAttrString(class_attr, "__name__");
          if (name_attr) {
            class_name = (char *)PyUnicode_1BYTE_DATA(name_attr);
            Py_DECREF(name_attr);
          }
          PyObject * module_attr = PyObject_GetAttrString(class_attr, "__module__");
          if (module_attr) {
            module_name = (char *)PyUnicode_1BYTE_DATA(module_attr);
            Py_DECREF(module_attr);
          }
          Py_DECREF(class_attr);
        }
      }
      if (!class_name || !module_name) {
        return false;
      }
      snprintf(full_classname_dest, sizeof(full_classname_dest), "%s.%s", module_name, class_name);
    }
    assert(strncmp("tl_ros2_interface.msg._robot_joint_param.RobotJointParam", full_classname_dest, 56) == 0);
  }
  tl_ros2_interface__msg__RobotJointParam * ros_message = _ros_message;
  {  // reduction_ratio
    PyObject * field = PyObject_GetAttrString(_pymsg, "reduction_ratio");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->reduction_ratio = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // encoder_resolution
    PyObject * field = PyObject_GetAttrString(_pymsg, "encoder_resolution");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->encoder_resolution = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // pos_sw_limit
    PyObject * field = PyObject_GetAttrString(_pymsg, "pos_sw_limit");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->pos_sw_limit = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // neg_sw_limit
    PyObject * field = PyObject_GetAttrString(_pymsg, "neg_sw_limit");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->neg_sw_limit = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // rated_rot_speed
    PyObject * field = PyObject_GetAttrString(_pymsg, "rated_rot_speed");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->rated_rot_speed = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // rated_derot_speed
    PyObject * field = PyObject_GetAttrString(_pymsg, "rated_derot_speed");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->rated_derot_speed = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // max_rot_speed
    PyObject * field = PyObject_GetAttrString(_pymsg, "max_rot_speed");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->max_rot_speed = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // max_derot_speed
    PyObject * field = PyObject_GetAttrString(_pymsg, "max_derot_speed");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->max_derot_speed = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // rated_vel
    PyObject * field = PyObject_GetAttrString(_pymsg, "rated_vel");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->rated_vel = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // rated_devel
    PyObject * field = PyObject_GetAttrString(_pymsg, "rated_devel");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->rated_devel = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // max_acc
    PyObject * field = PyObject_GetAttrString(_pymsg, "max_acc");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->max_acc = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // max_dec
    PyObject * field = PyObject_GetAttrString(_pymsg, "max_dec");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->max_dec = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // direction
    PyObject * field = PyObject_GetAttrString(_pymsg, "direction");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->direction = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }

  return true;
}

ROSIDL_GENERATOR_C_EXPORT
PyObject * tl_ros2_interface__msg__robot_joint_param__convert_to_py(void * raw_ros_message)
{
  /* NOTE(esteve): Call constructor of RobotJointParam */
  PyObject * _pymessage = NULL;
  {
    PyObject * pymessage_module = PyImport_ImportModule("tl_ros2_interface.msg._robot_joint_param");
    assert(pymessage_module);
    PyObject * pymessage_class = PyObject_GetAttrString(pymessage_module, "RobotJointParam");
    assert(pymessage_class);
    Py_DECREF(pymessage_module);
    _pymessage = PyObject_CallObject(pymessage_class, NULL);
    Py_DECREF(pymessage_class);
    if (!_pymessage) {
      return NULL;
    }
  }
  tl_ros2_interface__msg__RobotJointParam * ros_message = (tl_ros2_interface__msg__RobotJointParam *)raw_ros_message;
  {  // reduction_ratio
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->reduction_ratio);
    {
      int rc = PyObject_SetAttrString(_pymessage, "reduction_ratio", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // encoder_resolution
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->encoder_resolution);
    {
      int rc = PyObject_SetAttrString(_pymessage, "encoder_resolution", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // pos_sw_limit
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->pos_sw_limit);
    {
      int rc = PyObject_SetAttrString(_pymessage, "pos_sw_limit", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // neg_sw_limit
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->neg_sw_limit);
    {
      int rc = PyObject_SetAttrString(_pymessage, "neg_sw_limit", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // rated_rot_speed
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->rated_rot_speed);
    {
      int rc = PyObject_SetAttrString(_pymessage, "rated_rot_speed", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // rated_derot_speed
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->rated_derot_speed);
    {
      int rc = PyObject_SetAttrString(_pymessage, "rated_derot_speed", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // max_rot_speed
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->max_rot_speed);
    {
      int rc = PyObject_SetAttrString(_pymessage, "max_rot_speed", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // max_derot_speed
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->max_derot_speed);
    {
      int rc = PyObject_SetAttrString(_pymessage, "max_derot_speed", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // rated_vel
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->rated_vel);
    {
      int rc = PyObject_SetAttrString(_pymessage, "rated_vel", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // rated_devel
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->rated_devel);
    {
      int rc = PyObject_SetAttrString(_pymessage, "rated_devel", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // max_acc
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->max_acc);
    {
      int rc = PyObject_SetAttrString(_pymessage, "max_acc", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // max_dec
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->max_dec);
    {
      int rc = PyObject_SetAttrString(_pymessage, "max_dec", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // direction
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->direction);
    {
      int rc = PyObject_SetAttrString(_pymessage, "direction", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }

  // ownership of _pymessage is transferred to the caller
  return _pymessage;
}
