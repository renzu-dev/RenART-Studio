"""Inspect RenART's model exports independently using only the standard library."""
import base64
import json
import math
import os
from pathlib import Path
import struct
import unittest

DIR = Path(os.environ.get("RENART_PREVIEW_DIR", Path(__file__).resolve().parents[1] / "dist/screens"))


@unittest.skipUnless((DIR / "3d-edit.png").exists(), "Run the Windows workspace tests first")
class StudioExports(unittest.TestCase):
    def test_solstice(self):
        self.assertEqual((DIR / "Solstice.r3d").read_bytes()[:9], b"RenART3D\x01")
        obj = (DIR / "Solstice.obj").read_text("utf8").splitlines()
        verts = uv = faces = 0
        for line in obj:
            if line.startswith("v "):
                verts += 1
            if line.startswith("vt "):
                uv += 1
            if line.startswith("f "):
                ids = line.split()[1:]
                self.assertIn(len(ids), [3, 4])
                faces += len(ids) - 2
                for pair in ids:
                    v, t = map(int, pair.split("/"))
                    self.assertTrue(0 < v <= verts and 0 < t <= uv)
        self.assertGreater(faces, 20000)
        data = (DIR / "Solstice.glb").read_bytes()
        magic, version, size, count, kind = struct.unpack_from("<4sIII4s", data)
        self.assertEqual((magic, version, size, kind), (b"glTF", 2, len(data), b"JSON"))
        self.assertEqual(count % 4, 0)
        doc = json.loads(data[20:20 + count])
        length, kind = struct.unpack_from("<I4s", data, 20 + count)
        body = data[28 + count:]
        self.assertEqual((length, kind), (len(body), b"BIN\0"))
        embedded = json.loads((DIR / "Solstice.gltf").read_bytes())
        uri = embedded["buffers"][0].pop("uri")
        self.assertEqual(embedded, doc)
        self.assertEqual(base64.b64decode(uri.split(",", 1)[1], validate=True), body)
        self.assertEqual(len(doc["nodes"]), 46)
        self.assertEqual(len(doc["scenes"][0]["nodes"]), len(doc["nodes"]))
        triangles = 0
        for node in doc["nodes"]:
            for part in doc["meshes"][node["mesh"]]["primitives"]:
                self.assertLess(part["material"], len(doc["materials"]))
                counts = set()
                for key, dim in (("POSITION", 3), ("NORMAL", 3), ("TEXCOORD_0", 2)):
                    spec = doc["accessors"][part["attributes"][key]]
                    counts.add(spec["count"])
                    self.assertEqual((spec["componentType"], spec["type"]), (5126, f"VEC{dim}"))
                    view = doc["bufferViews"][spec["bufferView"]]
                    start, length = view["byteOffset"], view["byteLength"]
                    self.assertEqual(start % 4, 0)
                    self.assertLessEqual(start + length, len(body))
                    self.assertEqual(length, spec["count"] * dim * 4)
                    values = list(struct.iter_unpack(f"<{dim}f", body[start:start + length]))
                    self.assertTrue(all(math.isfinite(f) for v in values for f in v))
                    if key == "NORMAL":
                        self.assertTrue(all(abs(math.hypot(*v) - 1) < 1e-4 for v in values))
                    if key == "POSITION":
                        self.assertEqual(len(values) % 3, 0)
                        triangles += len(values) // 3
                        for bound, op in (("min", min), ("max", max)):
                            for a, b in zip(spec[bound], map(op, zip(*values))):
                                self.assertAlmostEqual(a, b, places=5)
                self.assertEqual(len(counts), 1)
        self.assertEqual(triangles, faces)
