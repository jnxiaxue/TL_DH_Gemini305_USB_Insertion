# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:msg/ToolParam.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import math  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_ToolParam(type):
    """Metaclass of message 'ToolParam'."""

    _CREATE_ROS_MESSAGE = None
    _CONVERT_FROM_PY = None
    _CONVERT_TO_PY = None
    _DESTROY_ROS_MESSAGE = None
    _TYPE_SUPPORT = None

    __constants = {
    }

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('tl_ros2_interface')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'tl_ros2_interface.msg.ToolParam')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__tool_param
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__tool_param
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__tool_param
            cls._TYPE_SUPPORT = module.type_support_msg__msg__tool_param
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__tool_param

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ToolParam(metaclass=Metaclass_ToolParam):
    """Message class 'ToolParam'."""

    __slots__ = [
        '_x',
        '_y',
        '_z',
        '_a',
        '_b',
        '_c',
        '_payload_mass',
        '_payload_inertia',
        '_payload_mass_center_x',
        '_payload_mass_center_y',
        '_payload_mass_center_z',
    ]

    _fields_and_field_types = {
        'x': 'double',
        'y': 'double',
        'z': 'double',
        'a': 'double',
        'b': 'double',
        'c': 'double',
        'payload_mass': 'double',
        'payload_inertia': 'double',
        'payload_mass_center_x': 'double',
        'payload_mass_center_y': 'double',
        'payload_mass_center_z': 'double',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.x = kwargs.get('x', float())
        self.y = kwargs.get('y', float())
        self.z = kwargs.get('z', float())
        self.a = kwargs.get('a', float())
        self.b = kwargs.get('b', float())
        self.c = kwargs.get('c', float())
        self.payload_mass = kwargs.get('payload_mass', float())
        self.payload_inertia = kwargs.get('payload_inertia', float())
        self.payload_mass_center_x = kwargs.get('payload_mass_center_x', float())
        self.payload_mass_center_y = kwargs.get('payload_mass_center_y', float())
        self.payload_mass_center_z = kwargs.get('payload_mass_center_z', float())

    def __repr__(self):
        typename = self.__class__.__module__.split('.')
        typename.pop()
        typename.append(self.__class__.__name__)
        args = []
        for s, t in zip(self.__slots__, self.SLOT_TYPES):
            field = getattr(self, s)
            fieldstr = repr(field)
            # We use Python array type for fields that can be directly stored
            # in them, and "normal" sequences for everything else.  If it is
            # a type that we store in an array, strip off the 'array' portion.
            if (
                isinstance(t, rosidl_parser.definition.AbstractSequence) and
                isinstance(t.value_type, rosidl_parser.definition.BasicType) and
                t.value_type.typename in ['float', 'double', 'int8', 'uint8', 'int16', 'uint16', 'int32', 'uint32', 'int64', 'uint64']
            ):
                if len(field) == 0:
                    fieldstr = '[]'
                else:
                    assert fieldstr.startswith('array(')
                    prefix = "array('X', "
                    suffix = ')'
                    fieldstr = fieldstr[len(prefix):-len(suffix)]
            args.append(s[1:] + '=' + fieldstr)
        return '%s(%s)' % ('.'.join(typename), ', '.join(args))

    def __eq__(self, other):
        if not isinstance(other, self.__class__):
            return False
        if self.x != other.x:
            return False
        if self.y != other.y:
            return False
        if self.z != other.z:
            return False
        if self.a != other.a:
            return False
        if self.b != other.b:
            return False
        if self.c != other.c:
            return False
        if self.payload_mass != other.payload_mass:
            return False
        if self.payload_inertia != other.payload_inertia:
            return False
        if self.payload_mass_center_x != other.payload_mass_center_x:
            return False
        if self.payload_mass_center_y != other.payload_mass_center_y:
            return False
        if self.payload_mass_center_z != other.payload_mass_center_z:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def x(self):
        """Message field 'x'."""
        return self._x

    @x.setter
    def x(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'x' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'x' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._x = value

    @builtins.property
    def y(self):
        """Message field 'y'."""
        return self._y

    @y.setter
    def y(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'y' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'y' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._y = value

    @builtins.property
    def z(self):
        """Message field 'z'."""
        return self._z

    @z.setter
    def z(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'z' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'z' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._z = value

    @builtins.property
    def a(self):
        """Message field 'a'."""
        return self._a

    @a.setter
    def a(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'a' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'a' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._a = value

    @builtins.property
    def b(self):
        """Message field 'b'."""
        return self._b

    @b.setter
    def b(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'b' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'b' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._b = value

    @builtins.property
    def c(self):
        """Message field 'c'."""
        return self._c

    @c.setter
    def c(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'c' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'c' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._c = value

    @builtins.property
    def payload_mass(self):
        """Message field 'payload_mass'."""
        return self._payload_mass

    @payload_mass.setter
    def payload_mass(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'payload_mass' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'payload_mass' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._payload_mass = value

    @builtins.property
    def payload_inertia(self):
        """Message field 'payload_inertia'."""
        return self._payload_inertia

    @payload_inertia.setter
    def payload_inertia(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'payload_inertia' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'payload_inertia' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._payload_inertia = value

    @builtins.property
    def payload_mass_center_x(self):
        """Message field 'payload_mass_center_x'."""
        return self._payload_mass_center_x

    @payload_mass_center_x.setter
    def payload_mass_center_x(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'payload_mass_center_x' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'payload_mass_center_x' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._payload_mass_center_x = value

    @builtins.property
    def payload_mass_center_y(self):
        """Message field 'payload_mass_center_y'."""
        return self._payload_mass_center_y

    @payload_mass_center_y.setter
    def payload_mass_center_y(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'payload_mass_center_y' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'payload_mass_center_y' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._payload_mass_center_y = value

    @builtins.property
    def payload_mass_center_z(self):
        """Message field 'payload_mass_center_z'."""
        return self._payload_mass_center_z

    @payload_mass_center_z.setter
    def payload_mass_center_z(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'payload_mass_center_z' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'payload_mass_center_z' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._payload_mass_center_z = value
