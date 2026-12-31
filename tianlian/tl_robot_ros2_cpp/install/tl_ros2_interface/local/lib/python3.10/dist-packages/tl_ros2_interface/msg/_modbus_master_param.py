# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:msg/ModbusMasterParam.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_ModbusMasterParam(type):
    """Metaclass of message 'ModbusMasterParam'."""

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
                'tl_ros2_interface.msg.ModbusMasterParam')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__msg__modbus_master_param
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__msg__modbus_master_param
            cls._CONVERT_TO_PY = module.convert_to_py_msg__msg__modbus_master_param
            cls._TYPE_SUPPORT = module.type_support_msg__msg__modbus_master_param
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__msg__modbus_master_param

            from tl_ros2_interface.msg import ModbusRTUParam
            if ModbusRTUParam.__class__._TYPE_SUPPORT is None:
                ModbusRTUParam.__class__.__import_type_support__()

            from tl_ros2_interface.msg import ModbusTCPParam
            if ModbusTCPParam.__class__._TYPE_SUPPORT is None:
                ModbusTCPParam.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ModbusMasterParam(metaclass=Metaclass_ModbusMasterParam):
    """Message class 'ModbusMasterParam'."""

    __slots__ = [
        '_type',
        '_start_addr',
        '_tcp',
        '_rtu',
    ]

    _fields_and_field_types = {
        'type': 'string',
        'start_addr': 'boolean',
        'tcp': 'tl_ros2_interface/ModbusTCPParam',
        'rtu': 'tl_ros2_interface/ModbusRTUParam',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['tl_ros2_interface', 'msg'], 'ModbusTCPParam'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['tl_ros2_interface', 'msg'], 'ModbusRTUParam'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.type = kwargs.get('type', str())
        self.start_addr = kwargs.get('start_addr', bool())
        from tl_ros2_interface.msg import ModbusTCPParam
        self.tcp = kwargs.get('tcp', ModbusTCPParam())
        from tl_ros2_interface.msg import ModbusRTUParam
        self.rtu = kwargs.get('rtu', ModbusRTUParam())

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
        if self.type != other.type:
            return False
        if self.start_addr != other.start_addr:
            return False
        if self.tcp != other.tcp:
            return False
        if self.rtu != other.rtu:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property  # noqa: A003
    def type(self):  # noqa: A003
        """Message field 'type'."""
        return self._type

    @type.setter  # noqa: A003
    def type(self, value):  # noqa: A003
        if __debug__:
            assert \
                isinstance(value, str), \
                "The 'type' field must be of type 'str'"
        self._type = value

    @builtins.property
    def start_addr(self):
        """Message field 'start_addr'."""
        return self._start_addr

    @start_addr.setter
    def start_addr(self, value):
        if __debug__:
            assert \
                isinstance(value, bool), \
                "The 'start_addr' field must be of type 'bool'"
        self._start_addr = value

    @builtins.property
    def tcp(self):
        """Message field 'tcp'."""
        return self._tcp

    @tcp.setter
    def tcp(self, value):
        if __debug__:
            from tl_ros2_interface.msg import ModbusTCPParam
            assert \
                isinstance(value, ModbusTCPParam), \
                "The 'tcp' field must be a sub message of type 'ModbusTCPParam'"
        self._tcp = value

    @builtins.property
    def rtu(self):
        """Message field 'rtu'."""
        return self._rtu

    @rtu.setter
    def rtu(self, value):
        if __debug__:
            from tl_ros2_interface.msg import ModbusRTUParam
            assert \
                isinstance(value, ModbusRTUParam), \
                "The 'rtu' field must be a sub message of type 'ModbusRTUParam'"
        self._rtu = value
