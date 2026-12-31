// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:msg/JobFileName.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__BUILDER_HPP_
#define TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/msg/detail/job_file_name__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace msg
{

namespace builder
{

class Init_JobFileName_file_name
{
public:
  Init_JobFileName_file_name()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::msg::JobFileName file_name(::tl_ros2_interface::msg::JobFileName::_file_name_type arg)
  {
    msg_.file_name = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::msg::JobFileName msg_;
};

}  // namespace builder

}  // namespace msg

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::msg::JobFileName>()
{
  return tl_ros2_interface::msg::builder::Init_JobFileName_file_name();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__MSG__DETAIL__JOB_FILE_NAME__BUILDER_HPP_
