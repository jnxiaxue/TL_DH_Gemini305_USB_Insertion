// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/MoveCommand.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/move_command__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const MoveCommand & msg,
  std::ostream & out)
{
  out << "{";
  // member: target_pos_value
  {
    if (msg.target_pos_value.size() == 0) {
      out << "target_pos_value: []";
    } else {
      out << "target_pos_value: [";
      size_t pending_items = msg.target_pos_value.size();
      for (auto item : msg.target_pos_value) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: target_pos_name
  {
    out << "target_pos_name: ";
    rosidl_generator_traits::value_to_yaml(msg.target_pos_name, out);
    out << ", ";
  }

  // member: target_pos_type
  {
    out << "target_pos_type: ";
    rosidl_generator_traits::value_to_yaml(msg.target_pos_type, out);
    out << ", ";
  }

  // member: coord
  {
    out << "coord: ";
    rosidl_generator_traits::value_to_yaml(msg.coord, out);
    out << ", ";
  }

  // member: velocity
  {
    out << "velocity: ";
    rosidl_generator_traits::value_to_yaml(msg.velocity, out);
    out << ", ";
  }

  // member: velocity_sync
  {
    out << "velocity_sync: ";
    rosidl_generator_traits::value_to_yaml(msg.velocity_sync, out);
    out << ", ";
  }

  // member: acc
  {
    out << "acc: ";
    rosidl_generator_traits::value_to_yaml(msg.acc, out);
    out << ", ";
  }

  // member: dec
  {
    out << "dec: ";
    rosidl_generator_traits::value_to_yaml(msg.dec, out);
    out << ", ";
  }

  // member: pl
  {
    out << "pl: ";
    rosidl_generator_traits::value_to_yaml(msg.pl, out);
    out << ", ";
  }

  // member: time
  {
    out << "time: ";
    rosidl_generator_traits::value_to_yaml(msg.time, out);
    out << ", ";
  }

  // member: tool_num
  {
    out << "tool_num: ";
    rosidl_generator_traits::value_to_yaml(msg.tool_num, out);
    out << ", ";
  }

  // member: user_num
  {
    out << "user_num: ";
    rosidl_generator_traits::value_to_yaml(msg.user_num, out);
    out << ", ";
  }

  // member: posidtype
  {
    out << "posidtype: ";
    rosidl_generator_traits::value_to_yaml(msg.posidtype, out);
    out << ", ";
  }

  // member: configuration
  {
    out << "configuration: ";
    rosidl_generator_traits::value_to_yaml(msg.configuration, out);
    out << ", ";
  }

  // member: spin
  {
    out << "spin: ";
    rosidl_generator_traits::value_to_yaml(msg.spin, out);
    out << ", ";
  }

  // member: para_sync
  {
    out << "para_sync: ";
    rosidl_generator_traits::value_to_yaml(msg.para_sync, out);
  }
  out << "}";
}  // NOLINT(readability/fn_size)

inline void to_block_style_yaml(
  const MoveCommand & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: target_pos_value
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.target_pos_value.size() == 0) {
      out << "target_pos_value: []\n";
    } else {
      out << "target_pos_value:\n";
      for (auto item : msg.target_pos_value) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: target_pos_name
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "target_pos_name: ";
    rosidl_generator_traits::value_to_yaml(msg.target_pos_name, out);
    out << "\n";
  }

  // member: target_pos_type
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "target_pos_type: ";
    rosidl_generator_traits::value_to_yaml(msg.target_pos_type, out);
    out << "\n";
  }

  // member: coord
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "coord: ";
    rosidl_generator_traits::value_to_yaml(msg.coord, out);
    out << "\n";
  }

  // member: velocity
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "velocity: ";
    rosidl_generator_traits::value_to_yaml(msg.velocity, out);
    out << "\n";
  }

  // member: velocity_sync
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "velocity_sync: ";
    rosidl_generator_traits::value_to_yaml(msg.velocity_sync, out);
    out << "\n";
  }

  // member: acc
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "acc: ";
    rosidl_generator_traits::value_to_yaml(msg.acc, out);
    out << "\n";
  }

  // member: dec
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "dec: ";
    rosidl_generator_traits::value_to_yaml(msg.dec, out);
    out << "\n";
  }

  // member: pl
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "pl: ";
    rosidl_generator_traits::value_to_yaml(msg.pl, out);
    out << "\n";
  }

  // member: time
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "time: ";
    rosidl_generator_traits::value_to_yaml(msg.time, out);
    out << "\n";
  }

  // member: tool_num
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "tool_num: ";
    rosidl_generator_traits::value_to_yaml(msg.tool_num, out);
    out << "\n";
  }

  // member: user_num
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "user_num: ";
    rosidl_generator_traits::value_to_yaml(msg.user_num, out);
    out << "\n";
  }

  // member: posidtype
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "posidtype: ";
    rosidl_generator_traits::value_to_yaml(msg.posidtype, out);
    out << "\n";
  }

  // member: configuration
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "configuration: ";
    rosidl_generator_traits::value_to_yaml(msg.configuration, out);
    out << "\n";
  }

  // member: spin
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "spin: ";
    rosidl_generator_traits::value_to_yaml(msg.spin, out);
    out << "\n";
  }

  // member: para_sync
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "para_sync: ";
    rosidl_generator_traits::value_to_yaml(msg.para_sync, out);
    out << "\n";
  }
}  // NOLINT(readability/fn_size)

inline std::string to_yaml(const MoveCommand & msg, bool use_flow_style = false)
{
  std::ostringstream out;
  if (use_flow_style) {
    to_flow_style_yaml(msg, out);
  } else {
    to_block_style_yaml(msg, out);
  }
  return out.str();
}

}  // namespace msg

}  // namespace tl_ros2_interface

namespace rosidl_generator_traits
{

[[deprecated("use tl_ros2_interface::msg::to_block_style_yaml() instead")]]
inline void to_yaml(
  const tl_ros2_interface::msg::MoveCommand & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::MoveCommand & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::MoveCommand>()
{
  return "tl_ros2_interface::msg::MoveCommand";
}

template<>
inline const char * name<tl_ros2_interface::msg::MoveCommand>()
{
  return "tl_ros2_interface/msg/MoveCommand";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::MoveCommand>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::MoveCommand>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::MoveCommand>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__MOVE_COMMAND__TRAITS_HPP_
