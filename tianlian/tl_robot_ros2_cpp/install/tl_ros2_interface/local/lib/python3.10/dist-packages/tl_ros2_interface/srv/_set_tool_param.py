# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:srv/SetToolParam.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_SetToolParam_Request(type):
    """Metaclass of message 'SetToolParam_Request'."""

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
                'tl_ros2_interface.srv.SetToolParam_Request')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__set_tool_param__request
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__set_tool_param__request
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__set_tool_param__request
            cls._TYPE_SUPPORT = module.type_support_msg__srv__set_tool_param__request
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__set_tool_param__request

            from tl_ros2_interface.msg import ToolParam
            if ToolParam.__class__._TYPE_SUPPORT is None:
                ToolParam.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class SetToolParam_Request(metaclass=Metaclass_SetToolParam_Request):
    """Message class 'SetToolParam_Request'."""

    __slots__ = [
        '_tool_num',
        '_param',
    ]

    _fields_and_field_types = {
        'tool_num': 'int32',
        'param': 'tl_ros2_interface/ToolParam',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['tl_ros2_interface', 'msg'], 'ToolParam'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.tool_num = kwargs.get('tool_num', int())
        from tl_ros2_interface.msg import ToolParam
        self.param = kwargs.get('param', ToolParam())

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
        if self.tool_num != other.tool_num:
            return False
        if self.param != other.param:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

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
    def param(self):
        """Message field 'param'."""
        return self._param

    @param.setter
    def param(self, value):
        if __debug__:
            from tl_ros2_interface.msg import ToolParam
            assert \
                isinstance(value, ToolParam), \
                "The 'param' field must be a sub message of type 'ToolParam'"
        self._param = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_SetToolParam_Response(type):
    """Metaclass of message 'SetToolParam_Response'."""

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
                'tl_ros2_interface.srv.SetToolParam_Response')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__set_tool_param__response
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__set_tool_param__response
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__set_tool_param__response
            cls._TYPE_SUPPORT = module.type_support_msg__srv__set_tool_param__response
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__set_tool_param__response

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class SetToolParam_Response(metaclass=Metaclass_SetToolParam_Response):
    """Message class 'SetToolParam_Response'."""

    __slots__ = [
        '_success',
        '_message',
    ]

    _fields_and_field_types = {
        'success': 'boolean',
        'message': 'string',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.success = kwargs.get('success', bool())
        self.message = kwargs.get('message', str())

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


class Metaclass_SetToolParam(type):
    """Metaclass of service 'SetToolParam'."""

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
                'tl_ros2_interface.srv.SetToolParam')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_srv__srv__set_tool_param

            from tl_ros2_interface.srv import _set_tool_param
            if _set_tool_param.Metaclass_SetToolParam_Request._TYPE_SUPPORT is None:
                _set_tool_param.Metaclass_SetToolParam_Request.__import_type_support__()
            if _set_tool_param.Metaclass_SetToolParam_Response._TYPE_SUPPORT is None:
                _set_tool_param.Metaclass_SetToolParam_Response.__import_type_support__()


class SetToolParam(metaclass=Metaclass_SetToolParam):
    from tl_ros2_interface.srv._set_tool_param import SetToolParam_Request as Request
    from tl_ros2_interface.srv._set_tool_param import SetToolParam_Response as Response

    def __init__(self):
        raise NotImplementedError('Service classes can not be instantiated')
