#!/usr/bin/env bash
set -eo pipefail

directory="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
workspace="$directory/../tianlian/tl_robot_ros2_cpp"
cache="${XDG_CACHE_HOME:-$HOME/.cache}/tcb605f_pico_sim"
prefix="$cache/ros_humble/opt/ros/humble"
service="$cache/xr/opt/apps/roboticsservice"
# XRoboToolkit's headset client uses TCP 63901 for controller data.
xr_port=tcp:63901

find_adb() {
  adb_path="$(command -v adb || true)"
  if [[ -x "$cache/platform-tools/adb" ]]; then
    adb_path="$cache/platform-tools/adb"
  fi
  if [[ -z "$adb_path" ]]; then
    printf 'Install Android Platform Tools or place adb in %s/platform-tools.\n' "$cache" >&2
    return 1
  fi
}

command_name="${1:-}"
if [[ $# -gt 0 ]]; then
  shift
fi

case "$command_name" in
  adb|install-headset)
    find_adb
    if [[ "$command_name" == adb ]]; then
      exec "$adb_path" "$@"
    fi
    apk="$cache/XRoboToolkit-PICO-1.1.1.apk"
    if [[ ! -f "$apk" ]]; then
      printf 'Download XRoboToolkit-PICO v1.1.1 to %s. See README.md.\n' "$apk" >&2
      exit 1
    fi
    printf '%s  %s\n' 6b2bb282405673d24abcb1980e3478b8f1052e90f7207b1f24cc56a59f8d8261 "$apk" |
      sha256sum --check --status
    exec "$adb_path" -d install -r "$apk"
    ;;
  usb-on|usb-status|usb-off)
    find_adb
    # -d selects a physical USB device and excludes wireless ADB sessions.
    if ! reverse_list="$("$adb_path" -d reverse --list)"; then
      printf 'Connect one PICO by USB and authorize USB debugging. Check with %s adb devices -l.\n' "$0" >&2
      exit 1
    fi
    route="$(printf '%s\n' "$reverse_list" | awk -v port="$xr_port" '$2 == port { print $3; exit }')"
    if [[ -n "$route" && "$route" != "$xr_port" ]]; then
      printf 'The headset port %s is already forwarded to %s. Existing forwarding was left unchanged.\n' "$xr_port" "$route" >&2
      exit 1
    fi
    case "$command_name" in
      usb-on)
        if [[ -z "$route" ]]; then
          "$adb_path" -d reverse --no-rebind "$xr_port" "$xr_port" >/dev/null
        fi
        printf 'USB forwarding is ready. In XRoboToolkit, manually connect to 127.0.0.1 and enable Controller and Send.\n'
        ;;
      usb-status)
        if [[ -z "$route" ]]; then
          printf 'USB forwarding is off. Run %s usb-on to enable it.\n' "$0"
          exit 1
        fi
        printf 'USB forwarding is active for 127.0.0.1:63901. Use probe to check for controller frames.\n'
        ;;
      usb-off)
        if [[ -n "$route" ]]; then
          "$adb_path" -d reverse --remove "$xr_port"
        fi
        printf 'USB forwarding is off. For Wi-Fi, select the computer LAN IP in XRoboToolkit.\n'
        ;;
    esac
    ;;
  probe)
    exec /usr/bin/python3 "$directory/pico_input.py" "$@"
    ;;
  prepare)
    mkdir -p "$cache"
    scratch="$(mktemp -d)"
    trap 'rm -rf -- "$scratch"' EXIT
    cd -- "$scratch"
    apt-get download ros-humble-geometric-shapes
    dpkg-deb --extract ros-humble-geometric-shapes_*.deb "$cache/ros_humble"
    printf 'Unpacked the matching ROS package under %s\n' "$prefix"
    ;;
  prepare-xr)
    if [[ "$(uname -m)" != x86_64 ]]; then
      printf 'This installer is for Ubuntu 22.04 x86_64. See README.md.\n' >&2
      exit 1
    fi
    mkdir -p "$cache"
    release=https://github.com/XR-Robotics/XRoboToolkit-PC-Service/releases/download/v1.0.0
    file=XRoboToolkit_PC_Service_1.0.0_ubuntu_22.04_amd64.deb
    sha256=61961067eb4b41f81ed7cae35f4690dbb0ddfefb329a12b24e0b90ebc46ada91
    temporary="$cache/$file.part"
    package="$cache/$file"
    if [[ ! -f "$package" ]]; then
      curl --fail --location --continue-at - --retry 2 --output "$temporary" "$release/$file"
      printf '%s  %s\n' "$sha256" "$temporary" | sha256sum --check --status
      mv -- "$temporary" "$package"
    fi
    printf '%s  %s\n' "$sha256" "$package" | sha256sum --check
    dpkg-deb --extract "$package" "$cache/xr"
    printf 'Unpacked XRoboToolkit PC Service under %s\n' "$service"
    ;;
  service)
    if [[ -x /opt/apps/roboticsservice/RoboticsServiceProcess ]]; then
      service=/opt/apps/roboticsservice
    elif [[ ! -x "$service/RoboticsServiceProcess" ]]; then
      printf 'Run %s prepare-xr first or install the official PC Service.\n' "$0" >&2
      exit 1
    fi
    cd -- "$service"
    export LD_LIBRARY_PATH="$service:$service/lib:$service/SDK/x64:${LD_LIBRARY_PATH:-}"
    export QT_PLUGIN_PATH="$service/plugins:${QT_PLUGIN_PATH:-}"
    export QT_QML_PATH="$service/qml:${QT_QML_PATH:-}"
    exec ./RoboticsServiceProcess
    ;;
  sim|pico|mock)
    source /opt/ros/humble/setup.bash
    source "$workspace/install/local_setup.bash"
    if [[ -d "$prefix/lib" ]]; then
      export LD_LIBRARY_PATH="$prefix/lib:${LD_LIBRARY_PATH:-}"
    fi

    # Keep the MoveIt and mock-controller topics isolated from real robots.
    export ROS_DOMAIN_ID="${PICO_SIM_ROS_DOMAIN_ID:-176}"
    export ROS_LOCALHOST_ONLY=1

    # The two input modes share a command topic, and each domain needs just one simulator.
    lock_role=teleop
    if [[ "$command_name" == sim ]]; then
      lock_role=sim
    fi
    mkdir -p "$cache"
    exec {lock_fd}>"$cache/$lock_role-$ROS_DOMAIN_ID.lock"
    if ! flock --nonblock "$lock_fd"; then
      if [[ "$lock_role" == sim ]]; then
        printf 'Simulation already running in ROS domain %s. Use its RViz window or stop it with Ctrl+C.\n' "$ROS_DOMAIN_ID" >&2
      else
        printf 'A mock or PICO input process is already running in ROS domain %s. Stop it with Ctrl+C before switching inputs.\n' "$ROS_DOMAIN_ID" >&2
      fi
      exit 1
    fi

    if [[ "$command_name" == sim ]]; then
      if ldd /opt/ros/humble/lib/moveit_ros_move_group/move_group | grep 'libgeometric_shapes.*not found'; then
        printf 'Run %s prepare to unpack the compatible dependency locally.\n' "$0" >&2
        exit 1
      fi
      exec ros2 launch "$directory/sim.launch.py" "$@"
    fi
    if [[ "$command_name" == mock ]]; then
      exec /usr/bin/python3 "$directory/teleop.py" --mock "$@"
    fi
    exec /usr/bin/python3 "$directory/teleop.py" "$@"
    ;;
  *)
    printf 'Usage: %s {adb|install-headset|usb-on|usb-status|usb-off|prepare|prepare-xr|service|sim|mock|probe|pico} [args]\n' "$0" >&2
    exit 2
    ;;
esac
