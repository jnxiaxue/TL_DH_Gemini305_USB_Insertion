# generated from rosidl_generator_py/resource/_idl.py.em
# with input from tl_ros2_interface:srv/CoordTransform.idl
# generated code does not contain a copyright notice


# Import statements for member types

# Member 'origin_pos'
# Member 'reference_pos'
import array  # noqa: E402, I100

import builtins  # noqa: E402, I100

import math  # noqa: E402, I100

import rosidl_parser.definition  # noqa: E402, I100


class Metaclass_CoordTransform_Request(type):
    """Metaclass of message 'CoordTransform_Request'."""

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
                'tl_ros2_interface.srv.CoordTransform_Request')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__coord_transform__request
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__coord_transform__request
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__coord_transform__request
            cls._TYPE_SUPPORT = module.type_support_msg__srv__coord_transform__request
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__coord_transform__request

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class CoordTransform_Request(metaclass=Metaclass_CoordTransform_Request):
    """Message class 'CoordTransform_Request'."""

    __slots__ = [
        '_origin_coord',
        '_target_coord',
        '_form',
        '_origin_pos',
        '_reference_pos',
    ]

    _fields_and_field_types = {
        'origin_coord': 'int32',
        'target_coord': 'int32',
        'form': 'int32',
        'origin_pos': 'sequence<double>',
        'reference_pos': 'sequence<double>',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.BasicType('int32'),  # noqa: E501
        rosidl_parser.definition.UnboundedSequence(rosidl_parser.definition.BasicType('double')),  # noqa: E501
        rosidl_parser.definition.UnboundedSequence(rosidl_parser.definition.BasicType('double')),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.origin_coord = kwargs.get('origin_coord', int())
        self.target_coord = kwargs.get('target_coord', int())
        self.form = kwargs.get('form', int())
        self.origin_pos = array.array('d', kwargs.get('origin_pos', []))
        self.reference_pos = array.array('d', kwargs.get('reference_pos', []))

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
        if self.origin_coord != other.origin_coord:
            return False
        if self.target_coord != other.target_coord:
            return False
        if self.form != other.form:
            return False
        if self.origin_pos != other.origin_pos:
            return False
        if self.reference_pos != other.reference_pos:
            return False
        return True

    @classmethod
    def get_fields_and_field_types(cls):
        from copy import copy
        return copy(cls._fields_and_field_types)

    @builtins.property
    def origin_coord(self):
        """Message field 'origin_coord'."""
        return self._origin_coord

    @origin_coord.setter
    def origin_coord(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'origin_coord' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'origin_coord' field must be an integer in [-2147483648, 2147483647]"
        self._origin_coord = value

    @builtins.property
    def target_coord(self):
        """Message field 'target_coord'."""
        return self._target_coord

    @target_coord.setter
    def target_coord(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'target_coord' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'target_coord' field must be an integer in [-2147483648, 2147483647]"
        self._target_coord = value

    @builtins.property
    def form(self):
        """Message field 'form'."""
        return self._form

    @form.setter
    def form(self, value):
        if __debug__:
            assert \
                isinstance(value, int), \
                "The 'form' field must be of type 'int'"
            assert value >= -2147483648 and value < 2147483648, \
                "The 'form' field must be an integer in [-2147483648, 2147483647]"
        self._form = value

    @builtins.property
    def origin_pos(self):
        """Message field 'origin_pos'."""
        return self._origin_pos

    @origin_pos.setter
    def origin_pos(self, value):
        if isinstance(value, array.array):
            assert value.typecode == 'd', \
                "The 'origin_pos' array.array() must have the type code of 'd'"
            self._origin_pos = value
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
                 all(isinstance(v, float) for v in value) and
                 all(not (val < -1.7976931348623157e+308 or val > 1.7976931348623157e+308) or math.isinf(val) for val in value)), \
                "The 'origin_pos' field must be a set or sequence and each value of type 'float' and each double in [-179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000, 179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000]"
        self._origin_pos = array.array('d', value)

    @builtins.property
    def reference_pos(self):
        """Message field 'reference_pos'."""
        return self._reference_pos

    @reference_pos.setter
    def reference_pos(self, value):
        if isinstance(value, array.array):
            assert value.typecode == 'd', \
                "The 'reference_pos' array.array() must have the type code of 'd'"
            self._reference_pos = value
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
                 all(isinstance(v, float) for v in value) and
                 all(not (val < -1.7976931348623157e+308 or val > 1.7976931348623157e+308) or math.isinf(val) for val in value)), \
                "The 'reference_pos' field must be a set or sequence and each value of type 'float' and each double in [-179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000, 179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000]"
        self._reference_pos = array.array('d', value)


# Import statements for member types

# Member 'target_pos'
# already imported above
# import array

# already imported above
# import builtins

# already imported above
# import math

# already imported above
# import rosidl_parser.definition


class Metaclass_CoordTransform_Response(type):
    """Metaclass of message 'CoordTransform_Response'."""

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
                'tl_ros2_interface.srv.CoordTransform_Response')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._CREATE_ROS_MESSAGE = module.create_ros_message_msg__srv__coord_transform__response
            cls._CONVERT_FROM_PY = module.convert_from_py_msg__srv__coord_transform__response
            cls._CONVERT_TO_PY = module.convert_to_py_msg__srv__coord_transform__response
            cls._TYPE_SUPPORT = module.type_support_msg__srv__coord_transform__response
            cls._DESTROY_ROS_MESSAGE = module.destroy_ros_message_msg__srv__coord_transform__response

    @classmethod
    def __prepare__(cls, name, bases, **kwargs):
        # list constant names here so that they appear in the help text of
        # the message class under "Data and other attributes defined here:"
        # as well as populate each message instance
        return {
        }


class CoordTransform_Response(metaclass=Metaclass_CoordTransform_Response):
    """Message class 'CoordTransform_Response'."""

    __slots__ = [
        '_success',
        '_message',
        '_target_pos',
    ]

    _fields_and_field_types = {
        'success': 'boolean',
        'message': 'string',
        'target_pos': 'sequence<double>',
    }

    SLOT_TYPES = (
        rosidl_parser.definition.BasicType('boolean'),  # noqa: E501
        rosidl_parser.definition.UnboundedString(),  # noqa: E501
        rosidl_parser.definition.UnboundedSequence(rosidl_parser.definition.BasicType('double')),  # noqa: E501
    )

    def __init__(self, **kwargs):
        assert all('_' + key in self.__slots__ for key in kwargs.keys()), \
            'Invalid arguments passed to constructor: %s' % \
            ', '.join(sorted(k for k in kwargs.keys() if '_' + k not in self.__slots__))
        self.success = kwargs.get('success', bool())
        self.message = kwargs.get('message', str())
        self.target_pos = array.array('d', kwargs.get('target_pos', []))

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
        if self.target_pos != other.target_pos:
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
    def target_pos(self):
        """Message field 'target_pos'."""
        return self._target_pos

    @target_pos.setter
    def target_pos(self, value):
        if isinstance(value, array.array):
            assert value.typecode == 'd', \
                "The 'target_pos' array.array() must have the type code of 'd'"
            self._target_pos = value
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
                 all(isinstance(v, float) for v in value) and
                 all(not (val < -1.7976931348623157e+308 or val > 1.7976931348623157e+308) or math.isinf(val) for val in value)), \
                "The 'target_pos' field must be a set or sequence and each value of type 'float' and each double in [-179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000, 179769313486231570814527423731704356798070567525844996598917476803157260780028538760589558632766878171540458953514382464234321326889464182768467546703537516986049910576551282076245490090389328944075868508455133942304583236903222948165808559332123348274797826204144723168738177180919299881250404026184124858368.000000]"
        self._target_pos = array.array('d', value)


class Metaclass_CoordTransform(type):
    """Metaclass of service 'CoordTransform'."""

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
                'tl_ros2_interface.srv.CoordTransform')
            logger.debug(
                'Failed to import needed modules for type support:\n' +
                traceback.format_exc())
        else:
            cls._TYPE_SUPPORT = module.type_support_srv__srv__coord_transform

            from tl_ros2_interface.srv import _coord_transform
            if _coord_transform.Metaclass_CoordTransform_Request._TYPE_SUPPORT is None:
                _coord_transform.Metaclass_CoordTransform_Request.__import_type_support__()
            if _coord_transform.Metaclass_CoordTransform_Response._TYPE_SUPPORT is None:
                _coord_transform.Metaclass_CoordTransform_Response.__import_type_support__()


class CoordTransform(metaclass=Metaclass_CoordTransform):
    from tl_ros2_interface.srv._coord_transform import CoordTransform_Request as Request
    from tl_ros2_interface.srv._coord_transform import CoordTransform_Response as Response

    def __init__(self):
        raise NotImplementedError('Service classes can not be instantiated')
