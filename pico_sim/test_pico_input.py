import ctypes
import json
import threading
import unittest

from pico_input import DEVICE_MISSING, STATE_JSON, DeviceState, Pico, decode_frame


def packet(pose="0.01,-0.02,0.03,0,0,0,1", grip=0.95, button_b=None, button_a=None):
    right = {"pose": pose, "grip": grip}
    if button_b is not None:
        right["secondaryButton"] = button_b
    if button_a is not None:
        right["primaryButton"] = button_a
    return json.dumps(
        {"value": json.dumps({"Controller": {"right": right}})}
    ).encode()


class PicoInputTest(unittest.TestCase):
    def test_decode_position_quaternion_and_grip(self):
        sample = decode_frame(packet())
        self.assertEqual(sample.pose, (0.01, -0.02, 0.03, 0.0, 0.0, 0.0, 1.0))
        self.assertEqual(sample.grip, 0.95)

    def test_decode_right_b(self):
        self.assertFalse(decode_frame(packet()).button_b)
        self.assertFalse(decode_frame(packet(button_b=False)).button_b)
        self.assertTrue(decode_frame(packet(button_b=True)).button_b)

    def test_decode_right_a_separately_from_b(self):
        self.assertFalse(decode_frame(packet()).button_a)
        self.assertFalse(decode_frame(packet(button_a=False, button_b=True)).button_a)
        sample = decode_frame(packet(button_a=True, button_b=False))
        self.assertTrue(sample.button_a)
        self.assertFalse(sample.button_b)

    def test_reject_malformed_frames(self):
        for data in (packet("NaN,0,0,0,0,0,1"), packet("0,0,0,0,0,0,0"), packet(grip=2)):
            with self.subTest(data=data), self.assertRaises(ValueError):
                decode_frame(data)

    def test_callback_and_disconnect(self):
        source = Pico.__new__(Pico)
        source.lock = threading.Lock()
        source.sample = source.device = None
        source.epoch = source.count = 0
        source.raw_count = 0
        source.last_rejection = None
        state = DeviceState(b"test", packet())
        source._receive(None, STATE_JSON, 0, ctypes.addressof(state))
        sample, epoch, count = source.read()
        self.assertEqual(sample.grip, 0.95)
        self.assertEqual((epoch, count), (0, 1))
        source._receive(None, DEVICE_MISSING, 0, None)
        self.assertEqual(source.read(), (None, 1, 1))

    def test_distinguish_tracking_frames_without_controller(self):
        source = Pico.__new__(Pico)
        source.lock = threading.Lock()
        source.sample = source.device = None
        source.epoch = source.count = source.raw_count = 0
        source.last_rejection = None
        state = DeviceState(b"test", b'{"functionName":"Tracking","value":"{\\"Input\\":1}"}')
        source._receive(None, STATE_JSON, 0, ctypes.addressof(state))
        self.assertEqual(source.read(), (None, 0, 0))
        self.assertEqual(source.diagnostics(), (1, "'Controller'"))


if __name__ == "__main__":
    unittest.main()
