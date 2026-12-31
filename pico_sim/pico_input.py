"""Read right-controller frames from the bundled PXREA library."""

import argparse
import ctypes
from dataclasses import dataclass
import json
import math
from pathlib import Path
import platform
import threading
import time


@dataclass(frozen=True)
class Sample:
    pose: tuple
    grip: float
    received: float
    button_b: bool = False
    button_a: bool = False


def decode_frame(payload):
    fields = json.loads(json.loads(payload)["value"])
    if fields.get("appState", {}).get("focus") is False:
        raise ValueError("headset app has lost focus")
    controller = fields["Controller"]["right"]
    pose = tuple(float(value) for value in controller["pose"].split(","))
    grip = float(controller["grip"])
    if len(pose) != 7 or not all(math.isfinite(value) for value in pose):
        raise ValueError("invalid controller pose")
    norm = math.hypot(*pose[3:])
    if not 0.5 <= norm <= 1.5 or not 0 <= grip <= 1:
        raise ValueError("invalid quaternion or grip")
    return Sample(
        pose[:3] + tuple(value / norm for value in pose[3:]),
        grip,
        time.monotonic(),
        button_b=controller.get("secondaryButton") is True,  # 右手柄的 secondaryButton 对应 B 键。
        button_a=controller.get("primaryButton") is True,  # 右手柄的 primaryButton 对应 A 键。
    )


class DeviceState(ctypes.Structure):
    _fields_ = [("device", ctypes.c_char * 32), ("json", ctypes.c_char * 16352)]


CALLBACK = ctypes.CFUNCTYPE(None, ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_void_p)
SERVER_DISCONNECT = 1 << 3
DEVICE_MISSING = 1 << 5
STATE_JSON = 1 << 25


class Pico:
    def __init__(self):
        arch = {"x86_64": "x86", "aarch64": "arm"}.get(platform.machine())
        if arch is None:
            raise RuntimeError("Unsupported PXREA architecture")
        project = Path(__file__).resolve().parents[1]
        path = project / "tianlian/tl_robot_ros2_cpp/src/tl_teleop/lib" / arch / "libPXREARobotSDK.so"
        self.lock = threading.Lock()
        self.device = None
        self.sample = None
        self.count = 0
        self.raw_count = 0
        self.last_rejection = None
        self.epoch = 0
        self.library = ctypes.CDLL(str(path))
        self.callback = CALLBACK(self._receive)
        self.library.PXREAInit.argtypes = [ctypes.c_void_p, CALLBACK, ctypes.c_uint]
        self.library.PXREAInit.restype = ctypes.c_int
        self.library.PXREADeinit.argtypes = []
        self.library.PXREADeinit.restype = ctypes.c_int
        result = self.library.PXREAInit(
            None, self.callback, STATE_JSON | SERVER_DISCONNECT | DEVICE_MISSING
        )
        if result != 0:
            raise RuntimeError(f"PXREAInit returned {result}. Check XRoboToolkit PC Service.")

    def _receive(self, _context, kind, _status, data):
        with self.lock:
            if kind in (SERVER_DISCONNECT, DEVICE_MISSING):
                self.sample = None
                self.device = None
                self.epoch += 1
            elif kind == STATE_JSON and data:
                state = ctypes.cast(data, ctypes.POINTER(DeviceState)).contents
                if self.device is not None and self.device != state.device:
                    return
                self.raw_count += 1
                try:
                    self.sample = decode_frame(state.json)
                    self.device = state.device
                    self.count += 1
                    self.last_rejection = None
                except (ValueError, KeyError, TypeError, AttributeError, OverflowError) as exc:
                    self.last_rejection = str(exc)
                    if self.sample is not None:
                        self.epoch += 1
                    self.sample = None

    def read(self):
        with self.lock:
            return self.sample, self.epoch, self.count

    def diagnostics(self):
        with self.lock:
            return self.raw_count, self.last_rejection

    def close(self):
        self.library.PXREADeinit()


def probe():
    parser = argparse.ArgumentParser(description="Read PICO right-controller data without ROS.")
    parser.add_argument("--seconds", type=float, default=25.0)
    args = parser.parse_args()
    source = Pico()
    print("Waiting for right-controller frames. Enable Controller and Send on PICO.", flush=True)
    start = time.monotonic()
    previous_count = 0
    received = False
    next_diagnostic = start
    try:
        while time.monotonic() - start < args.seconds:
            time.sleep(0.5)
            sample, _, count = source.read()
            if sample is not None and time.monotonic() - sample.received < 0.25:
                received = True
                xyz = " ".join(f"{value:+.3f}" for value in sample.pose[:3])
                quat = " ".join(f"{value:+.3f}" for value in sample.pose[3:])
                print(f"frames={count - previous_count:3d}/0.5s  grip={sample.grip:.2f}"
                      f"  A={int(sample.button_a)}  B={int(sample.button_b)}  xyz[m]={xyz}  xyzw={quat}",
                      flush=True)
            elif received:
                print("No fresh controller data", flush=True)
            elif time.monotonic() >= next_diagnostic:
                raw_count, rejection = source.diagnostics()
                if raw_count:
                    print(f"SDK frames received: {raw_count}. Right controller unavailable ({rejection}).",
                          flush=True)
                    if rejection in ("'Controller'", "'right'"):
                        print("Enable Tracking > Controller and Data & Control > Send on PICO.",
                              flush=True)
                next_diagnostic = time.monotonic() + 5
            previous_count = count
    except KeyboardInterrupt:
        pass
    finally:
        source.close()
    if not received:
        raw_count, _ = source.diagnostics()
        if raw_count:
            print(f"No usable right-controller frames, despite {raw_count} SDK frames.")
        else:
            print("No SDK frames received. Check PC Service, the PICO connection and Send.")
    return 0 if received else 1


if __name__ == "__main__":
    raise SystemExit(probe())
