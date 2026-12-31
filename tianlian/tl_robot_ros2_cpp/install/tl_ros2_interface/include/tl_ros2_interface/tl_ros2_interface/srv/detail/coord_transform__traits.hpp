// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:srv/CoordTransform.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/srv/detail/coord_transform__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const CoordTransform_Request & msg,
  std::ostream & out)
{
  out << "{";
  // member: origin_coord
  {
    out << "origin_coord: ";
    rosidl_generator_traits::value_to_yaml(msg.origin_coord, out);
    out << ", ";
  }

  // member: target_coord
  {
    out << "target_coord: ";
    rosidl_generator_traits::value_to_yaml(msg.target_coord, out);
    out << ", ";
  }

  // member: form
  {
    out << "form: ";
    rosidl_generator_traits::value_to_yaml(msg.form, out);
    out << ", ";
  }

  // member: origin_pos
  {
    if (msg.origin_pos.size() == 0) {
      out << "origin_pos: []";
    } else {
      out << "origin_pos: [";
      size_t pending_items = msg.origin_pos.size();
      for (auto item : msg.origin_pos) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: reference_pos
  {
    if (msg.reference_pos.size() == 0) {
      out << "reference_pos: []";
    } else {
      out << "reference_pos: [";
      size_t pending_items = msg.reference_pos.size();
      for (auto item : msg.reference_pos) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const CoordTransform_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: origin_coord
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "origin_coord: ";
    rosidl_generator_traits::value_to_yaml(msg.origin_coord, out);
    out << "\n";
  }

  // member: target_coord
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "target_coord: ";
    rosidl_generator_traits::value_to_yaml(msg.target_coord, out);
    out << "\n";
  }

  // member: form
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "form: ";
    rosidl_generator_traits::value_to_yaml(msg.form, out);
    out << "\n";
  }

  // member: origin_pos
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.origin_pos.size() == 0) {
      out << "origin_pos: []\n";
    } else {
      out << "origin_pos:\n";
      for (auto item : msg.origin_pos) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: reference_pos
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.reference_pos.size() == 0) {
      out << "reference_pos: []\n";
    } else {
      out << "reference_pos:\n";
      for (auto item : msg.reference_pos) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const CoordTransform_Request & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_generator_traits
{

[[deprecated("use tl_ros2_interface::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const tl_ros2_interface::srv::CoordTransform_Request & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::CoordTransform_Request & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::CoordTransform_Request>()
{
  return "tl_ros2_interface::srv::CoordTransform_Request";
}

template<>
inline const char * name<tl_ros2_interface::srv::CoordTransform_Request>()
{
  return "tl_ros2_interface/srv/CoordTransform_Request";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::CoordTransform_Request>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::CoordTransform_Request>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::CoordTransform_Request>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace tl_ros2_interface
{

namespace srv
{

inline void to_flow_style_yaml(
  const CoordTransform_Response & msg,
  std::ostream & out)
{
  out << "{";
  // member: success
  {
    out << "success: ";
    rosidl_generator_traits::value_to_yaml(msg.success, out);
    out << ", ";
  }

  // member: message
  {
    out << "message: ";
    rosidl_generator_traits::value_to_yaml(msg.message, out);
    out << ", ";
  }

  // member: target_pos
  {
    if (msg.target_pos.size() == 0) {
      out << "target_pos: []";
    } else {
      out << "target_pos: [";
      size_t pending_items = msg.target_pos.size();
      for (auto item : msg.target_pos) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const CoordTransform_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: success
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "success: ";
    rosidl_generator_traits::value_to_yaml(msg.success, out);
    out << "\n";
  }

  // member: message
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "message: ";
    rosidl_generator_traits::value_to_yaml(msg.message, out);
    out << "\n";
  }

  // member: target_pos
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.target_pos.size() == 0) {
      out << "target_pos: []\n";
    } else {
      out << "target_pos:\n";
      for (auto item : msg.target_pos) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const CoordTransform_Response & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace srv

}  // namespace tl_ros2_interface

namespace rosidl_generator_traits
{

[[deprecated("use tl_ros2_interface::srv::to_block_style_yaml() instead")]]
inline void to_yaml(
  const tl_ros2_interface::srv::CoordTransform_Response & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::srv::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::srv::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::srv::CoordTransform_Response & msg)
{
  return tl_ros2_interface::srv::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::srv::CoordTransform_Response>()
{
  return "tl_ros2_interface::srv::CoordTransform_Response";
}

template<>
inline const char * name<tl_ros2_interface::srv::CoordTransform_Response>()
{
  return "tl_ros2_interface/srv/CoordTransform_Response";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::CoordTransform_Response>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::srv::CoordTransform_Response>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::srv::CoordTransform_Response>
  : std::true_type {};

}  // namespace rosidl_generator_traits

namespace rosidl_generator_traits
{

template<>
inline const char * data_type<tl_ros2_interface::srv::CoordTransform>()
{
  return "tl_ros2_interface::srv::CoordTransform";
}

template<>
inline const char * name<tl_ros2_interface::srv::CoordTransform>()
{
  return "tl_ros2_interface/srv/CoordTransform";
}

template<>
struct has_fixed_size<tl_ros2_interface::srv::CoordTransform>
  : std::integral_constant<
    bool,
    has_fixed_size<tl_ros2_interface::srv::CoordTransform_Request>::value &&
    has_fixed_size<tl_ros2_interface::srv::CoordTransform_Response>::value
  >
{
};

template<>
struct has_bounded_size<tl_ros2_interface::srv::CoordTransform>
  : std::integral_constant<
    bool,
    has_bounded_size<tl_ros2_interface::srv::CoordTransform_Request>::value &&
    has_bounded_size<tl_ros2_interface::srv::CoordTransform_Response>::value
  >
{
};

template<>
struct is_service<tl_ros2_interface::srv::CoordTransform>
  : std::true_type
{
};

template<>
struct is_service_request<tl_ros2_interface::srv::CoordTransform_Request>
  : std::true_type
{
};

template<>
struct is_service_response<tl_ros2_interface::srv::CoordTransform_Response>
  : std::true_type
{
};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__SRV__DETAIL__COORD_TRANSFORM__TRAITS_HPP_
