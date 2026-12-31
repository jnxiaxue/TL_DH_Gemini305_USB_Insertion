# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:srv/ModbusRead.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_ModbusRead_Request(type):
    """Metaclass of message 'ModbusRead_Request'."""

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
                'tl_ros2_interface.srv.ModbusRead_Request')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__modbus_read__request
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__modbus_read__request
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__modbus_read__request
            cls._TYPE_SUPPORT = module.type_support_msg__srv__modbus_read__request
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__modbus_read__request

            from tl_ros2_interface.msg import ModbusMasterParam
            if ModbusMasterParam.__class__._TYPE_SUPPORT is None:
                ModbusMasterParam.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ModbusRead_Request(metaclass=Metaclass_ModbusRead_Request):
    """Message class 'ModbusRead_Request'."""

    __slots__ = [
        '_master_id',
        '_addr',
        '_quantity',
        '_master_param',
    ]

    _fields_and_field_types = {
        'master_id': 'int32',
        'addr': 'int32',
        'quantity': 'int32',
        'master_param': 'tl_ros2_interface/ModbusMasterParam',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['tl_ros2_interface', 'msg'], 'ModbusMasterParam'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.master_id = kwargs.get('master_id', int())
        self.addr = kwargs.get('addr', int())
        self.quantity = kwargs.get('quantity', int())
        from tl_ros2_interface.msg import ModbusMasterParam
        self.master_param = kwargs.get('master_param', ModbusMasterParam())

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
        if self.master_id != other.master_id:
            return False
        if self.addr != other.addr:
            return False
        if self.quantity != other.quantity:
            return False
        if self.master_param != other.master_param:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def master_id(self):
        """Message field 'master_id'."""
        return self._master_id

    @master_id.setter
    def master_id(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'master_id' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'master_id' field must be an integer in [-2147483648, 2147483647]"
        self._master_id = value

    @builtins.property
    def addr(self):
        """Message field 'addr'."""
        return self._addr

    @addr.setter
    def addr(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'addr' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'addr' field must be an integer in [-2147483648, 2147483647]"
        self._addr = value

    @builtins.property
    def quantity(self):
        """Message field 'quantity'."""
        return self._quantity

    @quantity.setter
    def quantity(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'quantity' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'quantity' field must be an integer in [-2147483648, 2147483647]"
        self._quantity = value

    @builtins.property
    def master_param(self):
        """Message field 'master_param'."""
        return self._master_param

    @master_param.setter
    def master_param(self, value):
        if __debug__:
            from tl_ros2_interface.msg import ModbusMasterParam
            assert \
                isinstance(value, ModbusMasterParam), \
                "The 'master_param' field must be a sub message of type 'ModbusMasterParam'"
        self._master_param = value


# Import statements for member types

# Member 'data'
import array  # noqa: E402, I100

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_ModbusRead_Response(type):
    """Metaclass of message 'ModbusRead_Response'."""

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
                'tl_ros2_interface.srv.ModbusRead_Response')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__modbus_read__response
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__modbus_read__response
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__modbus_read__response
            cls._TYPE_SUPPORT = module.type_support_msg__srv__modbus_read__response
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__modbus_read__response

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class ModbusRead_Response(metaclass=Metaclass_ModbusRead_Response):
    """Message class 'ModbusRead_Response'."""

    __slots__ = [
        '_success',
        '_message',
        '_data',
    ]

    _fields_and_field_types = {
        'success': 'boolean',
        'message': 'string',
        'data': 'sequence<int32>',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
        rosidl_parser.definition.UnboundedSequence(rosidl_parser.definition.BasicType('int32')),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.success = kwargs.get('success', bool())
        self.message = kwargs.get('message', str())
        self.data = array.array('i', kwargs.get('data', []))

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
        if self.success != other.success:
            return False
        if self.message != other.message:
            return False
        if self.data != other.data:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def success(self):
        """Message field 'success'."""
        return self._success

    @success.setter
    def success(self, value):
        if __debug__:
            assert \
                isinstance(value, bool), \
                "The 'success' field must be of type 'bool'"
        self._success = value

    @builtins.property
    def message(self):
        """Message field 'message'."""
        return self._message

    @message.setter
    def message(self, value):
        if __debug__:
            assert \
                isinstance(value, str), \
                "The 'message' field must be of type 'str'"
        self._message = value

    @builtins.property
    def data(self):
        """Message field 'data'."""
        return self._data

    @data.setter
    def data(self, value):
        if isinstance(value, array.array):
            assert value.typecode == 'i', \
                "The 'data' array.array() must have the type code of 'i'"
            self._data = value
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
                 all(isinstance(v, int) for v in value) and
                 all(val >= -2147483648 and val < 2147483648 for val in value)), \
                "The 'data' field must be a set or sequence and each value of type 'int' and each integer in [-2147483648, 2147483647]"
        self._data = array.array('i', value)


class Metaclass_ModbusRead(type):
    """Metaclass of service 'ModbusRead'."""

    _TYPE_SUPPORT = None

    @classmethod
    def __import_type_support__(cls):
        try:
            from rosidl_generator_py import import_type_support
            module = import_type_support('tl_ros2_interface')
        except ImportError:
            import logging
            import traceback
            logger = logging.getLogger(
                'tl_ros2_interface.srv.ModbusRead')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_srv__srv__modbus_read

            from tl_ros2_interface.srv import _modbus_read
            if _modbus_read.Metaclass_ModbusRead_Request._TYPE_SUPPORT is None:
                _modbus_read.Metaclass_ModbusRead_Request.__import_type_support__()
            if _modbus_read.Metaclass_ModbusRead_Response._TYPE_SUPPORT is None:
                _modbus_read.Metaclass_ModbusRead_Response.__import_type_support__()


class ModbusRead(metaclass=Metaclass_ModbusRead):
    from tl_ros2_interface.srv._modbus_read import ModbusRead_Request as Request
    from tl_ros2_interface.srv._modbus_read import ModbusRead_Response as Response

    def __init__(self):
        raise NotImplementedError('Service classes can not be instantiated')
