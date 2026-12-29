"""Read the Windows editor's real export fixtures without the RenART decoder."""
import base64
import json
import os
from pathlib import Path
import struct
import unittest
import zipfile
import zlib

SCREENS = Path(os.environ.get("RENART_PREVIEW_DIR", Path(__file__).resolve().parents[1] / "dist/screens"))


def chunks(data):
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError("Invalid PNG")
    i = 8
    while i < len(data):
        n, kind = struct.unpack_from(">I4s", data, i)
        start = i + 8
        end = start + n
        payload = data[start:end]
        if struct.unpack_from(">I", data, end)[0] != zlib.crc32(kind + payload):
            raise ValueError("Bad checksum")
        yield kind, payload
        i = end + 4


@unittest.skipUnless((SCREENS / "animation-edit.png").exists(), "Run the Windows capture tests first")
class AnimationExports(unittest.TestCase):
    def test_loop_timing_and_matching_png(self):
        blocks = list(chunks((SCREENS / "alpha.apng").read_bytes()))
        self.assertEqual(blocks[-1], (b"IEND", b""))
        self.assertEqual(dict(blocks)[b"acTL"], struct.pack(">II", 9, 0))
        frames = []
        seq = 0
        for kind, data in blocks:
            if kind in (b"fcTL", b"fdAT"):
                self.assertEqual(int.from_bytes(data[:4], "big"), seq)
                seq += 1
            if kind == b"fcTL":
                self.assertEqual(struct.unpack(">IIIIHHBB", data[4:]), (80, 50, 0, 0, 1, 24, 0, 0))
                frames.append(bytearray())
            if kind in (b"IDAT", b"fdAT"):
                frames[-1].extend(data[4:] if kind == b"fdAT" else data)
        still = list(chunks((SCREENS / "alpha.png").read_bytes()))
        self.assertEqual(dict(still)[b"IHDR"], dict(blocks)[b"IHDR"])
        decoded = [zlib.decompress(f) for f in frames]
        self.assertEqual(len(decoded), 9)
        self.assertNotEqual(decoded[0], decoded[-1])
        self.assertEqual(decoded[4], zlib.decompress(b"".join(d for k, d in still if k == b"IDAT")))

    def test_animated_image_layers(self):
        doc = json.loads((SCREENS / "alpha.json").read_bytes())
        self.assertEqual([doc[k] for k in ("w", "h", "fr", "ip", "op")], [80, 50, 24, 0, 9])
        self.assertEqual(len(doc["layers"]), 2)
        self.assertEqual({a["id"] for a in doc["assets"]}, {l["refId"] for l in doc["layers"]})
        for asset in doc["assets"]:
            url, data = asset["p"].split(",")
            self.assertEqual(url, "data:image/png;base64")
            self.assertIn(b"IDAT", dict(chunks(base64.b64decode(data, validate=True))))
        keys = doc["layers"][1]["ks"]
        for k in ("p", "s", "r", "o"):
            self.assertEqual([v["t"] for v in keys[k]["k"]], [0, 8])
        self.assertEqual(keys["o"]["k"][1]["s"], [30])
        with zipfile.ZipFile(SCREENS / "alpha.ora") as z:
            self.assertIsNone(z.testzip())
            self.assertEqual(z.read("mimetype"), b"image/openraster")
            self.assertIn("stack.xml", z.namelist())
