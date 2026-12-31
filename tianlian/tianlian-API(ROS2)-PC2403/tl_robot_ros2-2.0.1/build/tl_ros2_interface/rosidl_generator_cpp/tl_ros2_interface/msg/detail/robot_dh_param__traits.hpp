// generated from rosidl_generator_cpp/resource/idl__traits.hpp.em
// with input from tl_ros2_interface:msg/RobotDHParam.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__TRAITS_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__TRAITS_HPP_

#include <stdint.h>

#include <sstream>
#include <string>
#include <type_traits>

#include "tl_ros2_interface/msg/detail/robot_dh_param__struct.hpp"
#include "rosidl_runtime_cpp/traits.hpp"

namespace tl_ros2_interface
{

namespace msg
{

inline void to_flow_style_yaml(
  const RobotDHParam & msg,
  std::ostream & out)
{
  out << "{";
  // member: l1
  {
    out << "l1: ";
    rosidl_generator_traits::value_to_yaml(msg.l1, out);
    out << ", ";
  }

  // member: l2
  {
    out << "l2: ";
    rosidl_generator_traits::value_to_yaml(msg.l2, out);
    out << ", ";
  }

  // member: l3
  {
    out << "l3: ";
    rosidl_generator_traits::value_to_yaml(msg.l3, out);
    out << ", ";
  }

  // member: l4
  {
    out << "l4: ";
    rosidl_generator_traits::value_to_yaml(msg.l4, out);
    out << ", ";
  }

  // member: l5
  {
    out << "l5: ";
    rosidl_generator_traits::value_to_yaml(msg.l5, out);
    out << ", ";
  }

  // member: l6
  {
    out << "l6: ";
    rosidl_generator_traits::value_to_yaml(msg.l6, out);
    out << ", ";
  }

  // member: l7
  {
    out << "l7: ";
    rosidl_generator_traits::value_to_yaml(msg.l7, out);
    out << ", ";
  }

  // member: l8
  {
    out << "l8: ";
    rosidl_generator_traits::value_to_yaml(msg.l8, out);
    out << ", ";
  }

  // member: l9
  {
    out << "l9: ";
    rosidl_generator_traits::value_to_yaml(msg.l9, out);
    out << ", ";
  }

  // member: l10
  {
    out << "l10: ";
    rosidl_generator_traits::value_to_yaml(msg.l10, out);
    out << ", ";
  }

  // member: l11
  {
    out << "l11: ";
    rosidl_generator_traits::value_to_yaml(msg.l11, out);
    out << ", ";
  }

  // member: l12
  {
    out << "l12: ";
    rosidl_generator_traits::value_to_yaml(msg.l12, out);
    out << ", ";
  }

  // member: l13
  {
    out << "l13: ";
    rosidl_generator_traits::value_to_yaml(msg.l13, out);
    out << ", ";
  }

  // member: l14
  {
    out << "l14: ";
    rosidl_generator_traits::value_to_yaml(msg.l14, out);
    out << ", ";
  }

  // member: l15
  {
    out << "l15: ";
    rosidl_generator_traits::value_to_yaml(msg.l15, out);
    out << ", ";
  }

  // member: l16
  {
    out << "l16: ";
    rosidl_generator_traits::value_to_yaml(msg.l16, out);
    out << ", ";
  }

  // member: l17
  {
    out << "l17: ";
    rosidl_generator_traits::value_to_yaml(msg.l17, out);
    out << ", ";
  }

  // member: l18
  {
    out << "l18: ";
    rosidl_generator_traits::value_to_yaml(msg.l18, out);
    out << ", ";
  }

  // member: l19
  {
    out << "l19: ";
    rosidl_generator_traits::value_to_yaml(msg.l19, out);
    out << ", ";
  }

  // member: l20
  {
    out << "l20: ";
    rosidl_generator_traits::value_to_yaml(msg.l20, out);
    out << ", ";
  }

  // member: couple_coe_1_2
  {
    out << "couple_coe_1_2: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_1_2, out);
    out << ", ";
  }

  // member: couple_coe_2_3
  {
    out << "couple_coe_2_3: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_2_3, out);
    out << ", ";
  }

  // member: couple_coe_3_2
  {
    out << "couple_coe_3_2: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_3_2, out);
    out << ", ";
  }

  // member: couple_coe_3_4
  {
    out << "couple_coe_3_4: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_3_4, out);
    out << ", ";
  }

  // member: couple_coe_4_5
  {
    out << "couple_coe_4_5: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_4_5, out);
    out << ", ";
  }

  // member: couple_coe_4_6
  {
    out << "couple_coe_4_6: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_4_6, out);
    out << ", ";
  }

  // member: couple_coe_5_6
  {
    out << "couple_coe_5_6: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_5_6, out);
    out << ", ";
  }

  // member: dynamic_limit_max
  {
    out << "dynamic_limit_max: ";
    rosidl_generator_traits::value_to_yaml(msg.dynamic_limit_max, out);
    out << ", ";
  }

  // member: dynamic_limit_min
  {
    out << "dynamic_limit_min: ";
    rosidl_generator_traits::value_to_yaml(msg.dynamic_limit_min, out);
    out << ", ";
  }

  // member: pitch
  {
    out << "pitch: ";
    rosidl_generator_traits::value_to_yaml(msg.pitch, out);
    out << ", ";
  }

  // member: sliding_lead_value
  {
    out << "sliding_lead_value: ";
    rosidl_generator_traits::value_to_yaml(msg.sliding_lead_value, out);
    out << ", ";
  }

  // member: uplift_lead_value
  {
    out << "uplift_lead_value: ";
    rosidl_generator_traits::value_to_yaml(msg.uplift_lead_value, out);
    out << ", ";
  }

  // member: spray_distance
  {
    out << "spray_distance: ";
    rosidl_generator_traits::value_to_yaml(msg.spray_distance, out);
    out << ", ";
  }

  // member: three_axis_direction
  {
    out << "three_axis_direction: ";
    rosidl_generator_traits::value_to_yaml(msg.three_axis_direction, out);
    out << ", ";
  }

  // member: five_axis_direction
  {
    out << "five_axis_direction: ";
    rosidl_generator_traits::value_to_yaml(msg.five_axis_direction, out);
    out << ", ";
  }

  // member: two_axis_convertion_ratio
  {
    out << "two_axis_convertion_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.two_axis_convertion_ratio, out);
    out << ", ";
  }

  // member: three_axis_convertion_ratio
  {
    out << "three_axis_convertion_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.three_axis_convertion_ratio, out);
    out << ", ";
  }

  // member: amplification_ratio
  {
    out << "amplification_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.amplification_ratio, out);
    out << ", ";
  }

  // member: convertion_ratio_x
  {
    out << "convertion_ratio_x: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_x, out);
    out << ", ";
  }

  // member: convertion_ratio_y
  {
    out << "convertion_ratio_y: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_y, out);
    out << ", ";
  }

  // member: convertion_ratio_z
  {
    out << "convertion_ratio_z: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_z, out);
    out << ", ";
  }

  // member: convertion_ratio_j1
  {
    out << "convertion_ratio_j1: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_j1, out);
    out << ", ";
  }

  // member: convertion_ratio_j2
  {
    out << "convertion_ratio_j2: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_j2, out);
    out << ", ";
  }

  // member: convertion_ratio_j3
  {
    out << "convertion_ratio_j3: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_j3, out);
    out << ", ";
  }

  // member: upside_down
  {
    out << "upside_down: ";
    rosidl_generator_traits::value_to_yaml(msg.upside_down, out);
    out << ", ";
  }

  // member: pc
  {
    out << "pc: ";
    rosidl_generator_traits::value_to_yaml(msg.pc, out);
    out << ", ";
  }

  // member: sp
  {
    if (msg.sp.size() == 0) {
      out << "sp: []";
    } else {
      out << "sp: [";
      size_t pending_items = msg.sp.size();
      for (auto item : msg.sp) {
        rosidl_generator_traits::value_to_yaml(item, out);
        if (--pending_items > 0) {
          out << ", ";
        }
      }
      out << "]";
    }
    out << ", ";
  }

  // member: tl
  {
    if (msg.tl.size() == 0) {
      out << "tl: []";
    } else {
      out << "tl: [";
      size_t pending_items = msg.tl.size();
      for (auto item : msg.tl) {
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
  const RobotDHParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  // member: l1
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l1: ";
    rosidl_generator_traits::value_to_yaml(msg.l1, out);
    out << "\n";
  }

  // member: l2
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l2: ";
    rosidl_generator_traits::value_to_yaml(msg.l2, out);
    out << "\n";
  }

  // member: l3
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l3: ";
    rosidl_generator_traits::value_to_yaml(msg.l3, out);
    out << "\n";
  }

  // member: l4
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l4: ";
    rosidl_generator_traits::value_to_yaml(msg.l4, out);
    out << "\n";
  }

  // member: l5
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l5: ";
    rosidl_generator_traits::value_to_yaml(msg.l5, out);
    out << "\n";
  }

  // member: l6
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l6: ";
    rosidl_generator_traits::value_to_yaml(msg.l6, out);
    out << "\n";
  }

  // member: l7
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l7: ";
    rosidl_generator_traits::value_to_yaml(msg.l7, out);
    out << "\n";
  }

  // member: l8
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l8: ";
    rosidl_generator_traits::value_to_yaml(msg.l8, out);
    out << "\n";
  }

  // member: l9
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l9: ";
    rosidl_generator_traits::value_to_yaml(msg.l9, out);
    out << "\n";
  }

  // member: l10
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l10: ";
    rosidl_generator_traits::value_to_yaml(msg.l10, out);
    out << "\n";
  }

  // member: l11
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l11: ";
    rosidl_generator_traits::value_to_yaml(msg.l11, out);
    out << "\n";
  }

  // member: l12
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l12: ";
    rosidl_generator_traits::value_to_yaml(msg.l12, out);
    out << "\n";
  }

  // member: l13
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l13: ";
    rosidl_generator_traits::value_to_yaml(msg.l13, out);
    out << "\n";
  }

  // member: l14
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l14: ";
    rosidl_generator_traits::value_to_yaml(msg.l14, out);
    out << "\n";
  }

  // member: l15
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l15: ";
    rosidl_generator_traits::value_to_yaml(msg.l15, out);
    out << "\n";
  }

  // member: l16
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l16: ";
    rosidl_generator_traits::value_to_yaml(msg.l16, out);
    out << "\n";
  }

  // member: l17
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l17: ";
    rosidl_generator_traits::value_to_yaml(msg.l17, out);
    out << "\n";
  }

  // member: l18
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l18: ";
    rosidl_generator_traits::value_to_yaml(msg.l18, out);
    out << "\n";
  }

  // member: l19
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l19: ";
    rosidl_generator_traits::value_to_yaml(msg.l19, out);
    out << "\n";
  }

  // member: l20
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "l20: ";
    rosidl_generator_traits::value_to_yaml(msg.l20, out);
    out << "\n";
  }

  // member: couple_coe_1_2
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_1_2: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_1_2, out);
    out << "\n";
  }

  // member: couple_coe_2_3
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_2_3: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_2_3, out);
    out << "\n";
  }

  // member: couple_coe_3_2
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_3_2: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_3_2, out);
    out << "\n";
  }

  // member: couple_coe_3_4
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_3_4: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_3_4, out);
    out << "\n";
  }

  // member: couple_coe_4_5
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_4_5: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_4_5, out);
    out << "\n";
  }

  // member: couple_coe_4_6
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_4_6: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_4_6, out);
    out << "\n";
  }

  // member: couple_coe_5_6
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "couple_coe_5_6: ";
    rosidl_generator_traits::value_to_yaml(msg.couple_coe_5_6, out);
    out << "\n";
  }

  // member: dynamic_limit_max
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "dynamic_limit_max: ";
    rosidl_generator_traits::value_to_yaml(msg.dynamic_limit_max, out);
    out << "\n";
  }

  // member: dynamic_limit_min
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "dynamic_limit_min: ";
    rosidl_generator_traits::value_to_yaml(msg.dynamic_limit_min, out);
    out << "\n";
  }

  // member: pitch
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "pitch: ";
    rosidl_generator_traits::value_to_yaml(msg.pitch, out);
    out << "\n";
  }

  // member: sliding_lead_value
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "sliding_lead_value: ";
    rosidl_generator_traits::value_to_yaml(msg.sliding_lead_value, out);
    out << "\n";
  }

  // member: uplift_lead_value
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "uplift_lead_value: ";
    rosidl_generator_traits::value_to_yaml(msg.uplift_lead_value, out);
    out << "\n";
  }

  // member: spray_distance
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "spray_distance: ";
    rosidl_generator_traits::value_to_yaml(msg.spray_distance, out);
    out << "\n";
  }

  // member: three_axis_direction
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "three_axis_direction: ";
    rosidl_generator_traits::value_to_yaml(msg.three_axis_direction, out);
    out << "\n";
  }

  // member: five_axis_direction
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "five_axis_direction: ";
    rosidl_generator_traits::value_to_yaml(msg.five_axis_direction, out);
    out << "\n";
  }

  // member: two_axis_convertion_ratio
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "two_axis_convertion_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.two_axis_convertion_ratio, out);
    out << "\n";
  }

  // member: three_axis_convertion_ratio
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "three_axis_convertion_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.three_axis_convertion_ratio, out);
    out << "\n";
  }

  // member: amplification_ratio
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "amplification_ratio: ";
    rosidl_generator_traits::value_to_yaml(msg.amplification_ratio, out);
    out << "\n";
  }

  // member: convertion_ratio_x
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "convertion_ratio_x: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_x, out);
    out << "\n";
  }

  // member: convertion_ratio_y
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "convertion_ratio_y: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_y, out);
    out << "\n";
  }

  // member: convertion_ratio_z
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "convertion_ratio_z: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_z, out);
    out << "\n";
  }

  // member: convertion_ratio_j1
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "convertion_ratio_j1: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_j1, out);
    out << "\n";
  }

  // member: convertion_ratio_j2
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "convertion_ratio_j2: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_j2, out);
    out << "\n";
  }

  // member: convertion_ratio_j3
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "convertion_ratio_j3: ";
    rosidl_generator_traits::value_to_yaml(msg.convertion_ratio_j3, out);
    out << "\n";
  }

  // member: upside_down
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "upside_down: ";
    rosidl_generator_traits::value_to_yaml(msg.upside_down, out);
    out << "\n";
  }

  // member: pc
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    out << "pc: ";
    rosidl_generator_traits::value_to_yaml(msg.pc, out);
    out << "\n";
  }

  // member: sp
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.sp.size() == 0) {
      out << "sp: []\n";
    } else {
      out << "sp:\n";
      for (auto item : msg.sp) {
        if (indentation > 0) {
          out << std::string(indentation, ' ');
        }
        out << "- ";
        rosidl_generator_traits::value_to_yaml(item, out);
        out << "\n";
      }
    }
  }

  // member: tl
  {
    if (indentation > 0) {
      out << std::string(indentation, ' ');
    }
    if (msg.tl.size() == 0) {
      out << "tl: []\n";
    } else {
      out << "tl:\n";
      for (auto item : msg.tl) {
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

inline std::string to_yaml(const RobotDHParam & msg, bool use_flow_style = false)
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
  const tl_ros2_interface::msg::RobotDHParam & msg,
  std::ostream & out, size_t indentation = 0)
{
  tl_ros2_interface::msg::to_block_style_yaml(msg, out, indentation);
}

[[deprecated("use tl_ros2_interface::msg::to_yaml() instead")]]
inline std::string to_yaml(const tl_ros2_interface::msg::RobotDHParam & msg)
{
  return tl_ros2_interface::msg::to_yaml(msg);
}

template<>
inline const char * data_type<tl_ros2_interface::msg::RobotDHParam>()
{
  return "tl_ros2_interface::msg::RobotDHParam";
}

template<>
inline const char * name<tl_ros2_interface::msg::RobotDHParam>()
{
  return "tl_ros2_interface/msg/RobotDHParam";
}

template<>
struct has_fixed_size<tl_ros2_interface::msg::RobotDHParam>
  : std::integral_constant<bool, false> {};

template<>
struct has_bounded_size<tl_ros2_interface::msg::RobotDHParam>
  : std::integral_constant<bool, false> {};

template<>
struct is_message<tl_ros2_interface::msg::RobotDHParam>
  : std::true_type {};

}  // namespace rosidl_generator_traits

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__ROBOT_DH_PARAM__TRAITS_HPP_
