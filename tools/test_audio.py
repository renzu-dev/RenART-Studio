"""Check the Rust outputs with Python's independent PCM reader."""
import array
import math
import os
from pathlib import Path
import re
import sys
import unittest
import wave

DIR = Path(os.environ.get("RENART_PREVIEW_DIR", Path(__file__).resolve().parents[1] / "dist/screens"))


def read(path):
    with wave.open(str(path), "rb") as f:
        assert (f.getnchannels(), f.getsampwidth(), f.getframerate()) == (2, 2, 48000)
        samples = array.array("h", f.readframes(f.getnframes()))
        assert len(samples) == 2 * f.getnframes()
    if sys.byteorder != "little":
        samples.byteswap()
    return samples


@unittest.skipUnless((DIR / "audio-edit.png").exists(), "Run the Windows workspace tests first")
class AudioExports(unittest.TestCase):
    def test_demo_mix(self):
        samples = read(DIR / "After-Hours.wav")
        self.assertEqual(len(samples), 2 * 792000)
        self.assertNotEqual(samples[::2], samples[1::2])
        self.assertTrue(9000 < max(map(abs, samples)) < 32767)
        with (DIR / "After-Hours.raudio").open("rb") as f:
            self.assertEqual(f.read(8), b"RAUDIO\x01\0")

    def test_stems_and_interchange(self):
        root = DIR / "After-Hours.stems"
        lof = (root / "Mix.lof").read_text("utf8")
        rpp = (root / "Mix.rpp").read_text("utf8")
        names = re.findall(r'file "([^"]+)" offset 0', lof)
        self.assertEqual(names, re.findall(r'FILE "([^"]+)"', rpp))
        self.assertEqual(len(set(names)), 5)
        self.assertEqual(rpp.count("<TRACK"), 5)
        tracks = [read(root / name) for name in names]
        self.assertEqual(len(set(map(len, tracks))), 3)
        self.assertTrue(all(max(map(abs, t)) > 500 for t in tracks))
        self.assertFalse(any(tracks[4][:4 * 48000 * 2]))
        self.assertTrue(any(tracks[4][4 * 48000 * 2:]))
        mix = read(DIR / "After-Hours.wav")
        gain = 10 ** (-1.5 / 20)
        for i in range(0, len(mix), 137):
            value = math.fsum(t[i] for t in tracks if i < len(t)) * gain
            self.assertLessEqual(abs(value - mix[i]), 3)
