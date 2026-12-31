# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:msg/ModbusRTUParam.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_ModbusRTUParam(type):
    """Metaclass of message 'ModbusRTUParam'."""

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
                'tl_ros2_interface.msg.ModbusRTUParam')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__modbus_rtu_param
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__modbus_rtu_param
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__modbus_rtu_param
            cls._TYPE_SUPPORT = module.type_support_msg__msg__modbus_rtu_param
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__modbus_rtu_param

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ModbusRTUParam(metaclass=Metaclass_ModbusRTUParam):
    """Message class 'ModbusRTUParam'."""

    __slots__ = [
        '_slave_id',
        '_port',
        '_baudrate',
        '_data_bit',
        '_stop_bit',
        '_check_bit',
    ]

    _fields_and_field_types = {
        'slave_id': 'int32',
        'port': 'int32',
        'baudrate': 'int32',
        'data_bit': 'int32',
        'stop_bit': 'int32',
        'check_bit': 'string',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.slave_id = kwargs.get('slave_id', int())
        self.port = kwargs.get('port', int())
        self.baudrate = kwargs.get('baudrate', int())
        self.data_bit = kwargs.get('data_bit', int())
        self.stop_bit = kwargs.get('stop_bit', int())
        self.check_bit = kwargs.get('check_bit', str())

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
        if self.slave_id != other.slave_id:
            return False
        if self.port != other.port:
            return False
        if self.baudrate != other.baudrate:
            return False
        if self.data_bit != other.data_bit:
            return False
        if self.stop_bit != other.stop_bit:
            return False
        if self.check_bit != other.check_bit:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def slave_id(self):
        """Message field 'slave_id'."""
        return self._slave_id

    @slave_id.setter
    def slave_id(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'slave_id' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'slave_id' field must be an integer in [-2147483648, 2147483647]"
        self._slave_id = value

    @builtins.property
    def port(self):
        """Message field 'port'."""
        return self._port

    @port.setter
    def port(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'port' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'port' field must be an integer in [-2147483648, 2147483647]"
        self._port = value

    @builtins.property
    def baudrate(self):
        """Message field 'baudrate'."""
        return self._baudrate

    @baudrate.setter
    def baudrate(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'baudrate' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'baudrate' field must be an integer in [-2147483648, 2147483647]"
        self._baudrate = value

    @builtins.property
    def data_bit(self):
        """Message field 'data_bit'."""
        return self._data_bit

    @data_bit.setter
    def data_bit(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'data_bit' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'data_bit' field must be an integer in [-2147483648, 2147483647]"
        self._data_bit = value

    @builtins.property
    def stop_bit(self):
        """Message field 'stop_bit'."""
        return self._stop_bit

    @stop_bit.setter
    def stop_bit(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'stop_bit' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'stop_bit' field must be an integer in [-2147483648, 2147483647]"
        self._stop_bit = value

    @builtins.property
    def check_bit(self):
        """Message field 'check_bit'."""
        return self._check_bit

    @check_bit.setter
    def check_bit(self, value):
        if __debug__:
            assert \
                isinstance(value, str), \
                "The 'check_bit' field must be of type 'str'"
        self._check_bit = value
