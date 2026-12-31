# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:msg/MoveCommand.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import math  # noqa: E402, I100

# Member 'target_pos_value'
import numpy  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_MoveCommand(type):
    """Metaclass of message 'MoveCommand'."""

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
                'tl_ros2_interface.msg.MoveCommand')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__move_command
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__move_command
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__move_command
            cls._TYPE_SUPPORT = module.type_support_msg__msg__move_command
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__move_command

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class MoveCommand(metaclass=Metaclass_MoveCommand):
    """Message class 'MoveCommand'."""

    __slots__ = [
        '_target_pos_value',
        '_coord',
        '_velocity',
        '_velocity_sync',
        '_acc',
        '_dec',
        '_pl',
        '_tool_num',
        '_user_num',
        '_para_sync',
    ]

    _fields_and_field_types = {
        'target_pos_value': 'double[14]',
        'coord': 'int32',
        'velocity': 'double',
        'velocity_sync': 'double',
        'acc': 'double',
        'dec': 'double',
        'pl': 'int32',
        'tool_num': 'int32',
        'user_num': 'int32',
        'para_sync': 'boolean',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.Array(rosidl_parser.definition.BasicType('double'), 14),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        if 'target_pos_value' not in kwargs:
            self.target_pos_value = numpy.zeros(14, dtype=numpy.float64)
        else:
            self.target_pos_value = kwargs.get('target_pos_value')
        self.coord = kwargs.get('coord', int())
        self.velocity = kwargs.get('velocity', float())
        self.velocity_sync = kwargs.get('velocity_sync', float())
        self.acc = kwargs.get('acc', float())
        self.dec = kwargs.get('dec', float())
        self.pl = kwargs.get('pl', int())
        self.tool_num = kwargs.get('tool_num', int())
        self.user_num = kwargs.get('user_num', int())
        self.para_sync = kwargs.get('para_sync', bool())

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
        if any(self.target_pos_value != other.target_pos_value):
            return False
        if self.coord != other.coord:
            return False
        if self.velocity != other.velocity:
            return False
        if self.velocity_sync != other.velocity_sync:
            return False
        if self.acc != other.acc:
            return False
        if self.dec != other.dec:
            return False
        if self.pl != other.pl:
            return False
        if self.tool_num != other.tool_num:
            return False
        if self.user_num != other.user_num:
            return False
        if self.para_sync != other.para_sync:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def target_pos_value(self):
        """Message field 'target_pos_value'."""
        return self._target_pos_value

    @target_pos_value.setter
    def target_pos_value(self, value):
        if isinstance(value, numpy.ndarray):
            assert value.dtype == numpy.float64, \
                "The 'target_pos_value' numpy.ndarray() must have the dtype of 'numpy.float64'"
            assert value.size == 14, \
                "The 'target_pos_value' numpy.ndarray() must have a size of 14"
            self._target_pos_value = value
            return
        if __debug__:
            from collections.abc import Sequence
            from collections.abc import Set
            from collections import UserList
            from collections import UserString
            assert \
                ((isinstance(value, Sequence) or
                  isinstance(value, Set) or
                  isinstance(value, UserList)) and
                 not isinstance(value, str) and
                 not isinstance(value, UserString) and
                 len(value) == 14 and
                 all(isinstance(v, float) for v in value) and
                 all(not (val < -1.7976931348623157e+308 or val > 1.7976931348623157e+308) or math.isinf(val) for val in value)), \
                "The 'target_pos_value' field must be a set or sequence with length 14 and each value of type 'float' and each double in [-179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000, 179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000]"
        self._target_pos_value = numpy.array(value, dtype=numpy.float64)

    @builtins.property
    def coord(self):
        """Message field 'coord'."""
        return self._coord

    @coord.setter
    def coord(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'coord' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'coord' field must be an integer in [-2147483648, 2147483647]"
        self._coord = value

    @builtins.property
    def velocity(self):
        """Message field 'velocity'."""
        return self._velocity

    @velocity.setter
    def velocity(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'velocity' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'velocity' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._velocity = value

    @builtins.property
    def velocity_sync(self):
        """Message field 'velocity_sync'."""
        return self._velocity_sync

    @velocity_sync.setter
    def velocity_sync(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'velocity_sync' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'velocity_sync' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._velocity_sync = value

    @builtins.property
    def acc(self):
        """Message field 'acc'."""
        return self._acc

    @acc.setter
    def acc(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'acc' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'acc' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._acc = value

    @builtins.property
    def dec(self):
        """Message field 'dec'."""
        return self._dec

    @dec.setter
    def dec(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'dec' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'dec' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._dec = value

    @builtins.property
    def pl(self):
        """Message field 'pl'."""
        return self._pl

    @pl.setter
    def pl(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'pl' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'pl' field must be an integer in [-2147483648, 2147483647]"
        self._pl = value

    @builtins.property
    def tool_num(self):
        """Message field 'tool_num'."""
        return self._tool_num

    @tool_num.setter
    def tool_num(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'tool_num' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'tool_num' field must be an integer in [-2147483648, 2147483647]"
        self._tool_num = value

    @builtins.property
    def user_num(self):
        """Message field 'user_num'."""
        return self._user_num

    @user_num.setter
    def user_num(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'user_num' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'user_num' field must be an integer in [-2147483648, 2147483647]"
        self._user_num = value

    @builtins.property
    def para_sync(self):
        """Message field 'para_sync'."""
        return self._para_sync

    @para_sync.setter
    def para_sync(self, value):
        if __debug__:
            assert \
                isinstance(value, bool), \
                "The 'para_sync' field must be of type 'bool'"
        self._para_sync = value
