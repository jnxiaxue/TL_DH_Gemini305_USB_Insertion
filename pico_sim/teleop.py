"""PICO Cartesian teleoperation for a local TCB605F mock ros2_control system."""

import argparse
import math
from pathlib import Path
import signal
import time
from xml.etree import ElementTree

from ament_index_python.packages import get_package_share_path
from builtin_interfaces.msg import Duration
from moveit_msgs.msg import MoveItErrorCodes
from moveit_msgs.srv import GetPositionIK
import numpy as np
from pico_input import Pico, Sample
import rclpy
from rclpy.node import Node
from rclpy.signals import SignalHandlerOptions
from rclpy.time import Time
from scipy.spatial.transform import Rotation
from sensor_msgs.msg import JointState
from tf2_ros import Buffer, TransformException, TransformListener
from trajectory_msgs.msg import JointTrajectory, JointTrajectoryPoint
import yaml

from sim_gripper import SimGripper


BASE = "link0"
TIP = "link6"
JOINTS = [f"joint{i}" for i in range(1, 7)]
FRAME_MAP = Rotation.from_matrix([[0, 0, -1], [-1, 0, 0], [0, 1, 0]])
INPUT_TIMEOUT = 0.25
TRAJECTORY_TIME_NS = 100_000_000
# 右手柄 B 键的零位在同目录 home_positions.yaml 里改，文件中的单位是度。
HOME_CONFIG = Path(__file__).with_name("home_positions.yaml")
HOME_TOLERANCE = math.radians(0.5)


def load_home_positions(path, joint_limits):
    with path.open() as stream:
        config = yaml.safe_load(stream)
    values = config.get("home_positions_deg") if isinstance(config, dict) else None
    if not isinstance(values, dict) or set(values) != set(JOINTS):
        raise ValueError("home_positions_deg must contain joint1 through joint6")
    positions = []
    for joint in JOINTS:
        if type(values[joint]) not in (int, float):
            raise ValueError(f"{joint} must be a number in degrees")
        position = math.radians(values[joint])
        lower, upper = joint_limits[joint]
        if not math.isfinite(position) or not lower <= position <= upper:
            raise ValueError(f"{joint} must be between {math.degrees(lower):.2f} and "
                             f"{math.degrees(upper):.2f} degrees")
        positions.append(position)
    return positions


def model_joint_limits():
    model = ElementTree.parse(get_package_share_path("tl_description") / "urdf/tcb605f.urdf")
    limits = {}
    for name in JOINTS:
        limit = model.find(f"./joint[@name='{name}']/limit")
        if limit is None:
            raise ValueError(f"No limits found for {name}")
        limits[name] = float(limit.attrib["lower"]), float(limit.attrib["upper"])
    return limits


class Mock:
    def __init__(self):
        self.start = time.monotonic()
        self.last_sample = None

    def read(self):
        now = time.monotonic()
        phase = (now - self.start) % 12.0
        x = y = angle = grip = 0.0
        if 1.5 <= phase < 4.5:
            part = min(1.0, (phase - 1.5) / 2.0)
            x, y, angle, grip = 0.12 * part, 0.035 * part, 0.18 * part, 1.0
        elif 5.5 <= phase < 7.5:
            part = (phase - 5.5) / 2.0
            x, grip = -0.14 * part, 1.0
        elif 7.5 <= phase < 8.2:
            return self.last_sample, 0, 0
        elif 8.2 <= phase < 9.5:
            # Simulate recovery while the grip is still held.
            x, grip = 0.19, 1.0
        self.last_sample = Sample(
            (x, y, 0.0, 0.0, 0.0, math.sin(angle / 2), math.cos(angle / 2)), grip, now
        )
        return self.last_sample, 0, 0

    def close(self):
        pass


def joint_positions(message):
    by_name = dict(zip(message.name, message.position))
    values = [by_name.get(joint, math.nan) for joint in JOINTS]
    return values if all(math.isfinite(value) for value in values) else None


class SimTeleop(Node):
    def __init__(self, source, position_only):
        super().__init__("pico_tcb605f_sim_teleop")
        self.source = source
        self.position_only = position_only
        self.joints = None
        self.joints_at = 0.0
        self.buffer = Buffer()
        self.listener = TransformListener(self.buffer, self)
        self.ik = self.create_client(GetPositionIK, "/compute_ik")
        self.trajectory = self.create_publisher(JointTrajectory, "/tcb_group_controller/joint_trajectory", 1)
        self.gripper = SimGripper(self, INPUT_TIMEOUT)
        self.joint_sub = self.create_subscription(JointState, "/joint_states", self.on_joints, 1)
        self.anchor = None
        self.pending = None
        self.sent_at = 0.0
        self.last_target = None
        self.last_warning = 0.0
        self.epoch = None
        self.saw_release = False
        self.saw_input = False
        self.last_waiting_reason = None
        self.b_armed = False
        self.home_target = None
        self.home_end = 0.0
        self.joint_limits = model_joint_limits()
        self.timer = self.create_timer(0.04, self.tick)
        if isinstance(source, Mock):
            self.get_logger().info("Input: mock. The virtual arm moves automatically; no PICO input is read.")
        else:
            self.get_logger().info(f"Input: PICO. Right A toggles gripper. Right B returns home. Config: {HOME_CONFIG}")

    def on_joints(self, message):
        now = time.monotonic()
        self.gripper.on_joints(message, now)
        positions = joint_positions(message)
        if positions is not None:
            self.joints = positions
            self.joints_at = now

    def publish(self, positions, nanosec=TRAJECTORY_TIME_NS):
        self.trajectory.publish(
            JointTrajectory(
                joint_names=JOINTS,
                points=[JointTrajectoryPoint(
                    positions=list(positions),
                    time_from_start=Duration(sec=nanosec // 1_000_000_000, nanosec=nanosec % 1_000_000_000),
                )],
            )
        )

    def stop(self, reason, *, hold=True):
        if self.pending is not None:
            self.ik.remove_pending_request(self.pending)
            self.pending = None
        if hold and (self.anchor is not None or self.home_target is not None):
            if self.joints is not None:
                self.publish(self.joints, nanosec=30_000_000)
            self.get_logger().info(f"Hold: {reason}")
        self.anchor = None
        self.home_target = None
        self.last_target = None
        self.saw_release = False

    def waiting_reason(self, now, sample):
        if self.trajectory.get_subscription_count() == 0:
            return "the virtual joint trajectory controller is unavailable"
        if self.joints is None or now - self.joints_at >= INPUT_TIMEOUT:
            return "virtual joint feedback is unavailable"
        if sample is None or now - sample.received >= INPUT_TIMEOUT:
            return "no fresh right-controller pose"
        return None

    def start_home(self, now):
        try:
            target = load_home_positions(HOME_CONFIG, self.joint_limits)
        except (OSError, ValueError, OverflowError, yaml.YAMLError) as exc:
            self.get_logger().error(f"Cannot return home. Check {HOME_CONFIG}: {exc}")
            return
        self.stop("right B pressed", hold=False)
        max_travel = max(abs(a - b) for a, b in zip(target, self.joints))
        seconds = max(2.0, max_travel / math.radians(30.0))
        self.home_target = target
        self.home_end = now + seconds
        self.publish(target, nanosec=round(seconds * 1_000_000_000))
        degrees = ", ".join(f"{math.degrees(value):.1f}" for value in target)
        self.get_logger().info(f"Right B: returning to [{degrees}] deg")

    def check_home(self, now):
        if now < self.home_end:
            return
        if max(abs(a - b) for a, b in zip(self.home_target, self.joints)) <= HOME_TOLERANCE:
            self.home_target = None
            self.get_logger().info("Home reached. Release the grip before resuming teleop.")
        elif now > self.home_end + 1.0:
            self.stop("home position not reached")

    def capture_anchor(self, sample):
        try:
            transform = self.buffer.lookup_transform(BASE, TIP, Time()).transform
        except TransformException:
            return False
        t, q = transform.translation, transform.rotation
        self.anchor = (
            np.array(sample.pose[:3]),
            Rotation.from_quat(sample.pose[3:]),
            np.array([t.x, t.y, t.z]),
            Rotation.from_quat([q.x, q.y, q.z, q.w]),
        )
        self.get_logger().info("Grip engaged. Following relative hand motion.")
        return True

    def request_ik(self, sample):
        hand_xyz, hand_rotation, tool_xyz, tool_rotation = self.anchor
        delta = np.array(sample.pose[:3]) - hand_xyz
        delta_xyz = FRAME_MAP.apply(delta) * 0.35
        if np.linalg.norm(delta_xyz) > 0.15:
            delta_xyz *= 0.15 / np.linalg.norm(delta_xyz)
        xyz = tool_xyz + delta_xyz
        if not self.position_only:
            relative = Rotation.from_quat(sample.pose[3:]) * hand_rotation.inv()
            axis_delta = FRAME_MAP.apply(relative.as_rotvec()) * 0.60
            if np.linalg.norm(axis_delta) > 0.5:
                axis_delta *= 0.5 / np.linalg.norm(axis_delta)
            tool_rotation = Rotation.from_rotvec(axis_delta) * tool_rotation
        quat = tool_rotation.as_quat()
        target = np.concatenate((xyz, quat))
        if self.last_target is not None and np.linalg.norm(self.last_target - target) < 0.0005:
            return

        request = GetPositionIK.Request()
        ik = request.ik_request
        ik.group_name = "tcb_group"
        ik.ik_link_name = TIP
        ik.avoid_collisions = True
        ik.timeout.nanosec = 50_000_000
        # Keep MoveIt's current finger state for collision checking when seeding the six arm joints.
        ik.robot_state.is_diff = True
        ik.robot_state.joint_state.name = JOINTS
        ik.robot_state.joint_state.position = self.joints
        ik.pose_stamped.header.frame_id = BASE
        ik.pose_stamped.pose.position.x, ik.pose_stamped.pose.position.y, ik.pose_stamped.pose.position.z = xyz
        q = ik.pose_stamped.pose.orientation
        q.x, q.y, q.z, q.w = quat
        self.last_target = target
        self.pending = self.ik.call_async(request)
        self.sent_at = time.monotonic()

    def finish_ik(self, now):
        if not self.pending.done():
            if now - self.sent_at >= INPUT_TIMEOUT:
                self.stop("IK timeout, release grip to resume")
            return False
        response = self.pending.result()
        self.pending = None
        positions = (
            joint_positions(response.solution.joint_state)
            if response is not None and response.error_code.val == MoveItErrorCodes.SUCCESS
            else None
        )
        if positions is None or max(abs(a - b) for a, b in zip(positions, self.joints)) > 0.25:
            if now - self.last_warning > 2.0:
                if positions is None:
                    code = response.error_code.val if response else "no response"
                    self.get_logger().warning(f"IK response did not contain a usable solution (result {code})")
                else:
                    self.get_logger().warning("IK solution rejected because the joint change is too large")
                self.last_warning = now
        else:
            self.publish(positions)
        return True

    def tick(self):
        sample, epoch, _ = self.source.read()
        now = time.monotonic()
        if epoch != self.epoch:
            self.epoch = epoch
            self.b_armed = False
            self.gripper.update_button(None, now)
            self.stop("controller stream reset")
        fresh = sample is not None and now - sample.received < INPUT_TIMEOUT
        self.gripper.update_button(sample.button_a if fresh else None, now)
        if fresh and not self.saw_input:
            self.saw_input = True
            self.get_logger().info("Right-controller data received.")
        waiting_reason = self.waiting_reason(now, sample)
        if waiting_reason:
            if waiting_reason != self.last_waiting_reason:
                self.get_logger().info(f"Waiting: {waiting_reason}")
            self.last_waiting_reason = waiting_reason
            self.b_armed = False
            self.stop(f"{waiting_reason}, release grip to resume")
            return
        b_pressed = sample.button_b and self.b_armed
        self.b_armed = not sample.button_b
        if self.home_target is not None:
            self.check_home(now)
            return
        if b_pressed:
            self.start_home(now)
            return
        if not self.ik.service_is_ready():
            reason = "MoveIt /compute_ik is unavailable"
            if self.last_waiting_reason != reason:
                self.get_logger().info(f"Waiting: {reason}")
            self.last_waiting_reason = reason
            self.stop(reason)
            return
        if self.last_waiting_reason:
            self.get_logger().info("Input and simulation ready. Release the grip, then squeeze to follow.")
            self.last_waiting_reason = None
        if sample.grip <= 0.65:
            self.stop("grip released")
            self.saw_release = True
            return
        if self.anchor is None:
            if not self.saw_release or sample.grip < 0.85 or not self.capture_anchor(sample):
                return
        if self.pending is not None and not self.finish_ik(now):
            return
        self.request_ik(sample)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--mock", action="store_true")
    parser.add_argument("--position-only", action="store_true")
    args = parser.parse_args()
    source = Mock() if args.mock else Pico()
    rclpy.init(signal_handler_options=SignalHandlerOptions.NO)
    node = SimTeleop(source, args.position_only)
    stopping = False

    def request_stop(_signum, _frame):
        nonlocal stopping
        stopping = True

    signal.signal(signal.SIGINT, request_stop)
    signal.signal(signal.SIGTERM, request_stop)
    try:
        while rclpy.ok() and not stopping:
            rclpy.spin_once(node, timeout_sec=0.1)
    except (KeyboardInterrupt, rclpy.executors.ExternalShutdownException):
        pass
    finally:
        if rclpy.ok():
            node.stop("shutdown")
        source.close()
        node.destroy_node()
        rclpy.try_shutdown()


if __name__ == "__main__":
    main()
