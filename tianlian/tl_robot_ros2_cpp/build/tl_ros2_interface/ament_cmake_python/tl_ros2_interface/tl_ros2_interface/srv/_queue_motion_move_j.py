# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:srv/QueueMotionMoveJ.idl
# generated code does not contain a copyright notice


# Import statements for member types

import builtins  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_QueueMotionMoveJ_Request(type):
    """Metaclass of message 'QueueMotionMoveJ_Request'."""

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
                'tl_ros2_interface.srv.QueueMotionMoveJ_Request')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__queue_motion_move_j__request
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__queue_motion_move_j__request
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__queue_motion_move_j__request
            cls._TYPE_SUPPORT = module.type_support_msg__srv__queue_motion_move_j__request
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__queue_motion_move_j__request

            from tl_ros2_interface.msg import MoveCommand
            if MoveCommand.__class__._TYPE_SUPPORT is None:
                MoveCommand.__class__.__import_type_support__()

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class QueueMotionMoveJ_Request(metaclass=Metaclass_QueueMotionMoveJ_Request):
    """Message class 'QueueMotionMoveJ_Request'."""

    __slots__ = [
        '_is_continue',
        '_cmd',
    ]

    _fields_and_field_types = {
        'is_continue': 'boolean',
        'cmd': 'tl_ros2_interface/MoveCommand',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
        rosidl_parser.definition.NamespacedType(['tl_ros2_interface', 'msg'], 'MoveCommand'),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.is_continue = kwargs.get('is_continue', bool())
        from tl_ros2_interface.msg import MoveCommand
        self.cmd = kwargs.get('cmd', MoveCommand())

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
        if self.is_continue != other.is_continue:
            return False
        if self.cmd != other.cmd:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def is_continue(self):
        """Message field 'is_continue'."""
        return self._is_continue

    @is_continue.setter
    def is_continue(self, value):
        if __debug__:
            assert \
                isinstance(value, bool), \
                "The 'is_continue' field must be of type 'bool'"
        self._is_continue = value

    @builtins.property
    def cmd(self):
        """Message field 'cmd'."""
        return self._cmd

    @cmd.setter
    def cmd(self, value):
        if __debug__:
            from tl_ros2_interface.msg import MoveCommand
            assert \
                isinstance(value, MoveCommand), \
                "The 'cmd' field must be a sub message of type 'MoveCommand'"
        self._cmd = value


# Import statements for member types

# already imported above
# import builtins

# already imported above
# import rosidl_parser.definition


class Metaclass_QueueMotionMoveJ_Response(type):
    """Metaclass of message 'QueueMotionMoveJ_Response'."""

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
                'tl_ros2_interface.srv.QueueMotionMoveJ_Response')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__queue_motion_move_j__response
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__queue_motion_move_j__response
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__queue_motion_move_j__response
            cls._TYPE_SUPPORT = module.type_support_msg__srv__queue_motion_move_j__response
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__queue_motion_move_j__response

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class QueueMotionMoveJ_Response(metaclass=Metaclass_QueueMotionMoveJ_Response):
    """Message class 'QueueMotionMoveJ_Response'."""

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


class Metaclass_QueueMotionMoveJ(type):
    """Metaclass of service 'QueueMotionMoveJ'."""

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
                'tl_ros2_interface.srv.QueueMotionMoveJ')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_srv__srv__queue_motion_move_j

            from tl_ros2_interface.srv import _queue_motion_move_j
            if _queue_motion_move_j.Metaclass_QueueMotionMoveJ_Request._TYPE_SUPPORT is None:
                _queue_motion_move_j.Metaclass_QueueMotionMoveJ_Request.__import_type_support__()
            if _queue_motion_move_j.Metaclass_QueueMotionMoveJ_Response._TYPE_SUPPORT is None:
                _queue_motion_move_j.Metaclass_QueueMotionMoveJ_Response.__import_type_support__()


class QueueMotionMoveJ(metaclass=Metaclass_QueueMotionMoveJ):
    from tl_ros2_interface.srv._queue_motion_move_j import QueueMotionMoveJ_Request as Request
    from tl_ros2_interface.srv._queue_motion_move_j import QueueMotionMoveJ_Response as Response

    def __init__(self):
        raise NotImplementedError('Service classes can not be instantiated')
