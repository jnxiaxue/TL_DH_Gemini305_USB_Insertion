# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:msg/RobotJointParam.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import math  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_RobotJointParam(type):
    """Metaclass of message 'RobotJointParam'."""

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
                'tl_ros2_interface.msg.RobotJointParam')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__robot_joint_param
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__robot_joint_param
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__robot_joint_param
            cls._TYPE_SUPPORT = module.type_support_msg__msg__robot_joint_param
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__robot_joint_param

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class RobotJointParam(metaclass=Metaclass_RobotJointParam):
    """Message class 'RobotJointParam'."""

    __slots__ = [
        '_reduction_ratio',
        '_encoder_resolution',
        '_pos_sw_limit',
        '_neg_sw_limit',
        '_rated_rot_speed',
        '_rated_derot_speed',
        '_max_rot_speed',
        '_max_derot_speed',
        '_rated_vel',
        '_rated_devel',
        '_max_acc',
        '_max_dec',
        '_direction',
    ]

    _fields_and_field_types = {
        'reduction_ratio': 'double',
        'encoder_resolution': 'int32',
        'pos_sw_limit': 'double',
        'neg_sw_limit': 'double',
        'rated_rot_speed': 'double',
        'rated_derot_speed': 'double',
        'max_rot_speed': 'double',
        'max_derot_speed': 'double',
        'rated_vel': 'double',
        'rated_devel': 'double',
        'max_acc': 'double',
        'max_dec': 'double',
        'direction': 'int32',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('double'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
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
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.reduction_ratio = kwargs.get('reduction_ratio', float())
        self.encoder_resolution = kwargs.get('encoder_resolution', int())
        self.pos_sw_limit = kwargs.get('pos_sw_limit', float())
        self.neg_sw_limit = kwargs.get('neg_sw_limit', float())
        self.rated_rot_speed = kwargs.get('rated_rot_speed', float())
        self.rated_derot_speed = kwargs.get('rated_derot_speed', float())
        self.max_rot_speed = kwargs.get('max_rot_speed', float())
        self.max_derot_speed = kwargs.get('max_derot_speed', float())
        self.rated_vel = kwargs.get('rated_vel', float())
        self.rated_devel = kwargs.get('rated_devel', float())
        self.max_acc = kwargs.get('max_acc', float())
        self.max_dec = kwargs.get('max_dec', float())
        self.direction = kwargs.get('direction', int())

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
        if self.reduction_ratio != other.reduction_ratio:
            return False
        if self.encoder_resolution != other.encoder_resolution:
            return False
        if self.pos_sw_limit != other.pos_sw_limit:
            return False
        if self.neg_sw_limit != other.neg_sw_limit:
            return False
        if self.rated_rot_speed != other.rated_rot_speed:
            return False
        if self.rated_derot_speed != other.rated_derot_speed:
            return False
        if self.max_rot_speed != other.max_rot_speed:
            return False
        if self.max_derot_speed != other.max_derot_speed:
            return False
        if self.rated_vel != other.rated_vel:
            return False
        if self.rated_devel != other.rated_devel:
            return False
        if self.max_acc != other.max_acc:
            return False
        if self.max_dec != other.max_dec:
            return False
        if self.direction != other.direction:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def reduction_ratio(self):
        """Message field 'reduction_ratio'."""
        return self._reduction_ratio

    @reduction_ratio.setter
    def reduction_ratio(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'reduction_ratio' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'reduction_ratio' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._reduction_ratio = value

    @builtins.property
    def encoder_resolution(self):
        """Message field 'encoder_resolution'."""
        return self._encoder_resolution

    @encoder_resolution.setter
    def encoder_resolution(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'encoder_resolution' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'encoder_resolution' field must be an integer in [-2147483648, 2147483647]"
        self._encoder_resolution = value

    @builtins.property
    def pos_sw_limit(self):
        """Message field 'pos_sw_limit'."""
        return self._pos_sw_limit

    @pos_sw_limit.setter
    def pos_sw_limit(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'pos_sw_limit' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'pos_sw_limit' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._pos_sw_limit = value

    @builtins.property
    def neg_sw_limit(self):
        """Message field 'neg_sw_limit'."""
        return self._neg_sw_limit

    @neg_sw_limit.setter
    def neg_sw_limit(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'neg_sw_limit' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'neg_sw_limit' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._neg_sw_limit = value

    @builtins.property
    def rated_rot_speed(self):
        """Message field 'rated_rot_speed'."""
        return self._rated_rot_speed

    @rated_rot_speed.setter
    def rated_rot_speed(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'rated_rot_speed' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'rated_rot_speed' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._rated_rot_speed = value

    @builtins.property
    def rated_derot_speed(self):
        """Message field 'rated_derot_speed'."""
        return self._rated_derot_speed

    @rated_derot_speed.setter
    def rated_derot_speed(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'rated_derot_speed' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'rated_derot_speed' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._rated_derot_speed = value

    @builtins.property
    def max_rot_speed(self):
        """Message field 'max_rot_speed'."""
        return self._max_rot_speed

    @max_rot_speed.setter
    def max_rot_speed(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'max_rot_speed' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'max_rot_speed' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._max_rot_speed = value

    @builtins.property
    def max_derot_speed(self):
        """Message field 'max_derot_speed'."""
        return self._max_derot_speed

    @max_derot_speed.setter
    def max_derot_speed(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'max_derot_speed' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'max_derot_speed' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._max_derot_speed = value

    @builtins.property
    def rated_vel(self):
        """Message field 'rated_vel'."""
        return self._rated_vel

    @rated_vel.setter
    def rated_vel(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'rated_vel' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'rated_vel' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._rated_vel = value

    @builtins.property
    def rated_devel(self):
        """Message field 'rated_devel'."""
        return self._rated_devel

    @rated_devel.setter
    def rated_devel(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'rated_devel' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'rated_devel' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._rated_devel = value

    @builtins.property
    def max_acc(self):
        """Message field 'max_acc'."""
        return self._max_acc

    @max_acc.setter
    def max_acc(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'max_acc' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'max_acc' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._max_acc = value

    @builtins.property
    def max_dec(self):
        """Message field 'max_dec'."""
        return self._max_dec

    @max_dec.setter
    def max_dec(self, value):
        if __debug__:
            assert \
                isinstance(value, float), \
                "The 'max_dec' field must be of type 'float'"
            assert not (value < -1.7976931348623157e+308 or value > 1.7976931348623157e+308) or math.isinf(value), \
                "The 'max_dec' field must be a double in [-1.7976931348623157e+308, 1.7976931348623157e+308]"
        self._max_dec = value

    @builtins.property
    def direction(self):
        """Message field 'direction'."""
        return self._direction

    @direction.setter
    def direction(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'direction' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'direction' field must be an integer in [-2147483648, 2147483647]"
        self._direction = value
