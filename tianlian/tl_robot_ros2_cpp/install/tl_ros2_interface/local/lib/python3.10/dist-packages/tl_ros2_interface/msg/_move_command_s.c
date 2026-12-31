// generated from rosidl_generator_py/resource/_idl_support.c.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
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
#include "tl_ros2_interface/msg/detail/move_command__struct.h"
#include "tl_ros2_interface/msg/detail/move_command__functions.h"

#include "rosidl_runtime_c/primitives_sequence.h"
#include "rosidl_runtime_c/primitives_sequence_functions.h"


ROSIDL_GENERATOR_C_EXPORT
bool tl_ros2_interface__msg__move_command__convert_from_py(PyObject * _pymsg, void * _ros_message)
{
  // check that the passed message is of the expected Python class
  {
    char full_classname_dest[48];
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
    assert(strncmp("tl_ros2_interface.msg._move_command.MoveCommand", full_classname_dest, 47) == 0);
  }
  tl_ros2_interface__msg__MoveCommand * ros_message = _ros_message;
  {  // target_pos_value
    PyObject * field = PyObject_GetAttrString(_pymsg, "target_pos_value");
    if (!field) {
      return false;
    }
    {
      // TODO(dirk-thomas) use a better way to check the type before casting
      assert(field->ob_type != NULL);
      assert(field->ob_type->tp_name != NULL);
      assert(strcmp(field->ob_type->tp_name, "numpy.ndarray") == 0);
      PyArrayObject * seq_field = (PyArrayObject *)field;
      Py_INCREF(seq_field);
      assert(PyArray_NDIM(seq_field) == 1);
      assert(PyArray_TYPE(seq_field) == NPY_FLOAT64);
      Py_ssize_t size = 14;
      double * dest = ros_message->target_pos_value;
      for (Py_ssize_t i = 0; i < size; ++i) {
        double tmp = *(npy_float64 *)PyArray_GETPTR1(seq_field, i);
        memcpy(&dest[i], &tmp, sizeof(double));
      }
      Py_DECREF(seq_field);
    }
    Py_DECREF(field);
  }
  {  // coord
    PyObject * field = PyObject_GetAttrString(_pymsg, "coord");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->coord = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // velocity
    PyObject * field = PyObject_GetAttrString(_pymsg, "velocity");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->velocity = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // velocity_sync
    PyObject * field = PyObject_GetAttrString(_pymsg, "velocity_sync");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->velocity_sync = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // acc
    PyObject * field = PyObject_GetAttrString(_pymsg, "acc");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->acc = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // dec
    PyObject * field = PyObject_GetAttrString(_pymsg, "dec");
    if (!field) {
      return false;
    }
    assert(PyFloat_Check(field));
    ros_message->dec = PyFloat_AS_DOUBLE(field);
    Py_DECREF(field);
  }
  {  // pl
    PyObject * field = PyObject_GetAttrString(_pymsg, "pl");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->pl = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // tool_num
    PyObject * field = PyObject_GetAttrString(_pymsg, "tool_num");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->tool_num = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // user_num
    PyObject * field = PyObject_GetAttrString(_pymsg, "user_num");
    if (!field) {
      return false;
    }
    assert(PyLong_Check(field));
    ros_message->user_num = (int32_t)PyLong_AsLong(field);
    Py_DECREF(field);
  }
  {  // para_sync
    PyObject * field = PyObject_GetAttrString(_pymsg, "para_sync");
    if (!field) {
      return false;
    }
    assert(PyBool_Check(field));
    ros_message->para_sync = (Py_True == field);
    Py_DECREF(field);
  }

  return true;
}

ROSIDL_GENERATOR_C_EXPORT
PyObject * tl_ros2_interface__msg__move_command__convert_to_py(void * raw_ros_message)
{
  /* NOTE(esteve): Call constructor of MoveCommand */
  PyObject * _pymessage = NULL;
  {
    PyObject * pymessage_module = PyImport_ImportModule("tl_ros2_interface.msg._move_command");
    assert(pymessage_module);
    PyObject * pymessage_class = PyObject_GetAttrString(pymessage_module, "MoveCommand");
    assert(pymessage_class);
    Py_DECREF(pymessage_module);
    _pymessage = PyObject_CallObject(pymessage_class, NULL);
    Py_DECREF(pymessage_class);
    if (!_pymessage) {
      return NULL;
    }
  }
  tl_ros2_interface__msg__MoveCommand * ros_message = (tl_ros2_interface__msg__MoveCommand *)raw_ros_message;
  {  // target_pos_value
    PyObject * field = NULL;
    field = PyObject_GetAttrString(_pymessage, "target_pos_value");
    if (!field) {
      return NULL;
    }
    assert(field->ob_type != NULL);
    assert(field->ob_type->tp_name != NULL);
    assert(strcmp(field->ob_type->tp_name, "numpy.ndarray") == 0);
    PyArrayObject * seq_field = (PyArrayObject *)field;
    assert(PyArray_NDIM(seq_field) == 1);
    assert(PyArray_TYPE(seq_field) == NPY_FLOAT64);
    assert(sizeof(npy_float64) == sizeof(double));
    npy_float64 * dst = (npy_float64 *)PyArray_GETPTR1(seq_field, 0);
    double * src = &(ros_message->target_pos_value[0]);
    memcpy(dst, src, 14 * sizeof(double));
    Py_DECREF(field);
  }
  {  // coord
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->coord);
    {
      int rc = PyObject_SetAttrString(_pymessage, "coord", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // velocity
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->velocity);
    {
      int rc = PyObject_SetAttrString(_pymessage, "velocity", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // velocity_sync
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->velocity_sync);
    {
      int rc = PyObject_SetAttrString(_pymessage, "velocity_sync", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // acc
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->acc);
    {
      int rc = PyObject_SetAttrString(_pymessage, "acc", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // dec
    PyObject * field = NULL;
    field = PyFloat_FromDouble(ros_message->dec);
    {
      int rc = PyObject_SetAttrString(_pymessage, "dec", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // pl
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->pl);
    {
      int rc = PyObject_SetAttrString(_pymessage, "pl", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // tool_num
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->tool_num);
    {
      int rc = PyObject_SetAttrString(_pymessage, "tool_num", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // user_num
    PyObject * field = NULL;
    field = PyLong_FromLong(ros_message->user_num);
    {
      int rc = PyObject_SetAttrString(_pymessage, "user_num", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }
  {  // para_sync
    PyObject * field = NULL;
    field = PyBool_FromLong(ros_message->para_sync ? 1 : 0);
    {
      int rc = PyObject_SetAttrString(_pymessage, "para_sync", field);
      Py_DECREF(field);
      if (rc) {
        return NULL;
      }
    }
  }

  // ownership of _pymessage is transferred to the caller
  return _pymessage;
}
