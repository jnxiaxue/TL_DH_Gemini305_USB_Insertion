from pathlib import Path

from launch import LaunchDescription
from launch.actions import DeclareLaunchArgument
from launch.conditions import IfCondition
from launch.substitutions import LaunchConfiguration
from launch_ros.actions import Node
from moveit_configs_utils import MoveItConfigsBuilder
from moveit_configs_utils.launches import (
    generate_move_group_launch,
    generate_rsp_launch,
    generate_spawn_controllers_launch,
)


def generate_launch_description():
    directory = Path(__file__).resolve().parent
    initial_positions = directory / "initial_positions.yaml"
    gripper = directory / "gripper"
    config = (
        MoveItConfigsBuilder("tl_tcb605f", package_name="tl_tcb605f_config")
        .robot_description(
            file_path=str(gripper / "tcb605f_with_gripper.urdf.xacro"),
            mappings={
                "use_real_hardware": "false",
                "initial_positions_file": str(initial_positions),
                "gripper_directory": str(gripper),
            },
        )
        .robot_description_semantic(file_path=str(gripper / "tcb605f_with_gripper.srdf.xacro"))
        .planning_pipelines(pipelines=["ompl"], default_planning_pipeline="ompl")
        .to_moveit_configs()
    )
    return LaunchDescription(
        [
            DeclareLaunchArgument("use_rviz", default_value="true"),
            *generate_rsp_launch(config).entities,
            *generate_move_group_launch(config).entities,
            Node(
                package="rviz2",
                executable="rviz2",
                arguments=["-d", str(directory / "sim.rviz")],
                condition=IfCondition(LaunchConfiguration("use_rviz")),
                output="screen",
            ),
            Node(
                package="controller_manager",
                executable="ros2_control_node",
                parameters=[
                    config.robot_description,
                    str(config.package_path / "config/ros2_controllers.yaml"),
                    str(gripper / "ros2_controllers.yaml"),
                ],
                output="screen",
            ),
            *generate_spawn_controllers_launch(config).entities,
            Node(
                package="controller_manager",
                executable="spawner",
                arguments=["pge_gripper_controller"],
                output="screen",
            ),
        ]
    )
