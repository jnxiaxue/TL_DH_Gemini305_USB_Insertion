// generated from rosidl_generator_cpp/resource/idl__builder.hpp.em
// with input from tl_ros2_interface:action/PlayTrack.idl
// generated code does not contain a copyright notice

#ifndef TL_ROS2_INTERFACE__ACTION__DETAIL__PLAY_TRACK__BUILDER_HPP_
#define TL_ROS2_INTERFACE__ACTION__DETAIL__PLAY_TRACK__BUILDER_HPP_

#include <algorithm>
#include <utility>

#include "tl_ros2_interface/action/detail/play_track__struct.hpp"
#include "rosidl_runtime_cpp/message_initialization.hpp"


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_Goal_timeout_sec
{
public:
  explicit Init_PlayTrack_Goal_timeout_sec(::tl_ros2_interface::action::PlayTrack_Goal & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_Goal timeout_sec(::tl_ros2_interface::action::PlayTrack_Goal::_timeout_sec_type arg)
  {
    msg_.timeout_sec = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_Goal msg_;
};

class Init_PlayTrack_Goal_vel
{
public:
  Init_PlayTrack_Goal_vel()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_Goal_timeout_sec vel(::tl_ros2_interface::action::PlayTrack_Goal::_vel_type arg)
  {
    msg_.vel = std::move(arg);
    return Init_PlayTrack_Goal_timeout_sec(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_Goal msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_Goal>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_Goal_vel();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_Result_message
{
public:
  explicit Init_PlayTrack_Result_message(::tl_ros2_interface::action::PlayTrack_Result & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_Result message(::tl_ros2_interface::action::PlayTrack_Result::_message_type arg)
  {
    msg_.message = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_Result msg_;
};

class Init_PlayTrack_Result_success
{
public:
  Init_PlayTrack_Result_success()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_Result_message success(::tl_ros2_interface::action::PlayTrack_Result::_success_type arg)
  {
    msg_.success = std::move(arg);
    return Init_PlayTrack_Result_message(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_Result msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_Result>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_Result_success();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_Feedback_state
{
public:
  explicit Init_PlayTrack_Feedback_state(::tl_ros2_interface::action::PlayTrack_Feedback & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_Feedback state(::tl_ros2_interface::action::PlayTrack_Feedback::_state_type arg)
  {
    msg_.state = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_Feedback msg_;
};

class Init_PlayTrack_Feedback_progress
{
public:
  Init_PlayTrack_Feedback_progress()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_Feedback_state progress(::tl_ros2_interface::action::PlayTrack_Feedback::_progress_type arg)
  {
    msg_.progress = std::move(arg);
    return Init_PlayTrack_Feedback_state(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_Feedback msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_Feedback>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_Feedback_progress();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_SendGoal_Request_goal
{
public:
  explicit Init_PlayTrack_SendGoal_Request_goal(::tl_ros2_interface::action::PlayTrack_SendGoal_Request & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_SendGoal_Request goal(::tl_ros2_interface::action::PlayTrack_SendGoal_Request::_goal_type arg)
  {
    msg_.goal = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_SendGoal_Request msg_;
};

class Init_PlayTrack_SendGoal_Request_goal_id
{
public:
  Init_PlayTrack_SendGoal_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_SendGoal_Request_goal goal_id(::tl_ros2_interface::action::PlayTrack_SendGoal_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_PlayTrack_SendGoal_Request_goal(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_SendGoal_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_SendGoal_Request>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_SendGoal_Request_goal_id();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_SendGoal_Response_stamp
{
public:
  explicit Init_PlayTrack_SendGoal_Response_stamp(::tl_ros2_interface::action::PlayTrack_SendGoal_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_SendGoal_Response stamp(::tl_ros2_interface::action::PlayTrack_SendGoal_Response::_stamp_type arg)
  {
    msg_.stamp = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_SendGoal_Response msg_;
};

class Init_PlayTrack_SendGoal_Response_accepted
{
public:
  Init_PlayTrack_SendGoal_Response_accepted()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_SendGoal_Response_stamp accepted(::tl_ros2_interface::action::PlayTrack_SendGoal_Response::_accepted_type arg)
  {
    msg_.accepted = std::move(arg);
    return Init_PlayTrack_SendGoal_Response_stamp(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_SendGoal_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_SendGoal_Response>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_SendGoal_Response_accepted();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_GetResult_Request_goal_id
{
public:
  Init_PlayTrack_GetResult_Request_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  ::tl_ros2_interface::action::PlayTrack_GetResult_Request goal_id(::tl_ros2_interface::action::PlayTrack_GetResult_Request::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_GetResult_Request msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_GetResult_Request>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_GetResult_Request_goal_id();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_GetResult_Response_result
{
public:
  explicit Init_PlayTrack_GetResult_Response_result(::tl_ros2_interface::action::PlayTrack_GetResult_Response & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_GetResult_Response result(::tl_ros2_interface::action::PlayTrack_GetResult_Response::_result_type arg)
  {
    msg_.result = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_GetResult_Response msg_;
};

class Init_PlayTrack_GetResult_Response_status
{
public:
  Init_PlayTrack_GetResult_Response_status()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_GetResult_Response_result status(::tl_ros2_interface::action::PlayTrack_GetResult_Response::_status_type arg)
  {
    msg_.status = std::move(arg);
    return Init_PlayTrack_GetResult_Response_result(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_GetResult_Response msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_GetResult_Response>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_GetResult_Response_status();
}

}  // namespace tl_ros2_interface


namespace tl_ros2_interface
{

namespace action
{

namespace builder
{

class Init_PlayTrack_FeedbackMessage_feedback
{
public:
  explicit Init_PlayTrack_FeedbackMessage_feedback(::tl_ros2_interface::action::PlayTrack_FeedbackMessage & msg)
  : msg_(msg)
  {}
  ::tl_ros2_interface::action::PlayTrack_FeedbackMessage feedback(::tl_ros2_interface::action::PlayTrack_FeedbackMessage::_feedback_type arg)
  {
    msg_.feedback = std::move(arg);
    return std::move(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_FeedbackMessage msg_;
};

class Init_PlayTrack_FeedbackMessage_goal_id
{
public:
  Init_PlayTrack_FeedbackMessage_goal_id()
  : msg_(::rosidl_runtime_cpp::MessageInitialization::SKIP)
  {}
  Init_PlayTrack_FeedbackMessage_feedback goal_id(::tl_ros2_interface::action::PlayTrack_FeedbackMessage::_goal_id_type arg)
  {
    msg_.goal_id = std::move(arg);
    return Init_PlayTrack_FeedbackMessage_feedback(msg_);
  }

private:
  ::tl_ros2_interface::action::PlayTrack_FeedbackMessage msg_;
};

}  // namespace builder

}  // namespace action

template<typename MessageType>
auto build();

template<>
inline
auto build<::tl_ros2_interface::action::PlayTrack_FeedbackMessage>()
{
  return tl_ros2_interface::action::builder::Init_PlayTrack_FeedbackMessage_goal_id();
}

}  // namespace tl_ros2_interface

#endif  // TL_ROS2_INTERFACE__ACTION__DETAIL__PLAY_TRACK__BUILDER_HPP_
