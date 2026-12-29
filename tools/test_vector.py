"""Independent structure checks on the actual outputs of the Windows example."""
import os
import re
import struct
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

DIR = Path(os.environ.get("RENART_PREVIEW_DIR", Path(__file__).resolve().parents[1] / "dist/screens"))


@unittest.skipUnless((DIR / "vector-edit.png").exists(), "Run the Windows workspace tests first")
class VectorExports(unittest.TestCase):
    def test_svg_contains_real_paths(self):
        doc = ET.parse(DIR / "Ascent.svg").getroot()
        self.assertEqual(doc.get("viewBox"), "0 0 1200 750")
        paths = doc.findall(".//{*}path")
        self.assertEqual(len(paths), 25)
        self.assertTrue(any("C" in p.get("d") for p in paths))
        self.assertFalse(doc.findall(".//{*}image"))
        self.assertFalse(doc.findall(".//{*}text"))
        ids = {g.get("id") for g in doc.findall(".//{*}linearGradient")}
        self.assertGreater(len(ids), 2)
        for p in paths:
            if p.get("fill").startswith("url(#"):
                self.assertIn(p.get("fill")[5:-1], ids)

    def test_pdf_has_paths_and_valid_offsets(self):
        data = (DIR / "Ascent.pdf").read_bytes()
        self.assertTrue(data.startswith(b"%PDF-1.4"))
        self.assertIn(b"/MediaBox [0 0 900 562.5]", data)
        self.assertIn(b"/ShadingType 2", data)
        self.assertNotIn(b"/Subtype /Image", data)
        self.assertIn(b" c\n", data)
        offset = int(re.search(rb"startxref\n(\d+)\n%%EOF", data)[1])
        self.assertTrue(data[offset:].startswith(b"xref\n"))
        entries = re.findall(rb"(\d{10}) 00000 n ", data[offset:])
        self.assertEqual(len(entries), 4)
        for i, entry in enumerate(entries, 1):
            self.assertTrue(data[int(entry):].startswith(f"{i} 0 obj".encode()))

    def test_page_and_layer_dimensions(self):
        png = (DIR / "Ascent.png").read_bytes()
        self.assertEqual(struct.unpack(">II", png[16:24]), (1200, 750))
        with (DIR / "Ascent.psd").open("rb") as f:
            header = f.read(26)
            self.assertEqual(header[:4], b"8BPS")
            self.assertEqual(struct.unpack(">II", header[14:22]), (750, 1200))
            for _ in range(2):
                f.seek(int.from_bytes(f.read(4), "big"), 1)
            f.read(8)
            self.assertEqual(abs(int.from_bytes(f.read(2), "big", signed=True)), 25)
