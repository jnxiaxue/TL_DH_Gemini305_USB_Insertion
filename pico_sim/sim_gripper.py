"""Toggle the simulated PGE-50-26 independently of the arm's IK and grip state."""

import math
from pathlib import Path

from builtin_interfaces.msg import Duration
from trajectory_msgs.msg import JointTrajectory, JointTrajectoryPoint
import yaml


FINGER_JOINTS = ["pge_left_finger_joint", "pge_right_finger_joint"]
SETTINGS = Path(__file__).with_name("gripper") / "positions.yaml"


class SimGripper:
    def __init__(self, node, feedback_timeout):
        self.node = node
        self.feedback_timeout = feedback_timeout
        with SETTINGS.open() as stream:
            config = yaml.safe_load(stream)
        self.open_m, self.closed_m, limit_m, seconds = (
            float(config[k]) for k in ("open_m", "closed_m", "limit_m", "move_time_s")
        )
        if not (0 <= self.open_m < self.closed_m <= limit_m <= 0.0089):
            raise ValueError(f"{SETTINGS}: require 0 <= open_m < closed_m <= limit_m <= 0.0089")
        if not math.isfinite(seconds) or seconds <= 0:
            raise ValueError(f"{SETTINGS}: move_time_s must be positive and finite")
        self.duration_ns = round(seconds * 1_000_000_000)
        if not 0 < self.duration_ns < (1 << 31) * 1_000_000_000:
            raise ValueError(f"{SETTINGS}: move_time_s is outside the ROS duration range")
        self.publisher = node.create_publisher(
            JointTrajectory, "/pge_gripper_controller/joint_trajectory", 1
        )
        self.armed = False
        self.positions = None
        self.positions_at = 0.0
        self.target = None

    def on_joints(self, message, now):
        positions = dict(zip(message.name, message.position))
        fingers = [positions.get(joint, math.nan) for joint in FINGER_JOINTS]
        if all(math.isfinite(position) for position in fingers):
            if now - self.positions_at >= self.feedback_timeout:
                self.target = None
            self.positions = fingers
            self.positions_at = now
            if self.target is not None and max(abs(p - self.target) for p in fingers) <= 0.0001:
                self.target = None

    def update_button(self, button, now):
        pressed = button is True and self.armed
        # Require a released frame after startup or a lost connection.
        self.armed = button is False
        if not pressed:
            return
        if (self.positions is None or now - self.positions_at >= self.feedback_timeout
                or self.publisher.get_subscription_count() == 0):
            self.node.get_logger().warning("Right A ignored: virtual gripper controller is not ready.")
            return
        # While moving, reverse the last command. After a teleop restart use joint feedback.
        reference = self.target if self.target is not None else sum(self.positions) / len(self.positions)
        close = reference < (self.open_m + self.closed_m) / 2
        self.target = self.closed_m if close else self.open_m
        sec, nanosec = divmod(self.duration_ns, 1_000_000_000)
        self.publisher.publish(JointTrajectory(
            joint_names=FINGER_JOINTS,
            points=[JointTrajectoryPoint(
                positions=[self.target] * len(FINGER_JOINTS),
                time_from_start=Duration(sec=sec, nanosec=nanosec),
            )],
        ))
        action = "closing" if close else "opening"
        self.node.get_logger().info(f"Right A: {action} gripper ({1000 * self.target:.2f} mm per finger).")
