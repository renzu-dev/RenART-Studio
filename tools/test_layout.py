"""Check publication delivery independently with a small original IDML fixture."""
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest
from zipfile import ZIP_DEFLATED, ZIP_STORED, ZipFile

ROOT = Path(__file__).resolve().parents[1]
DIR = Path(os.environ.get("RENART_PREVIEW_DIR", ROOT / "dist/screens"))
EXE = ROOT / "target/release/renart-layout.exe"


def fixture(path, method):
    ns = 'xmlns:idPkg="http://ns.adobe.com/AdobeInDesign/idml/1.0/packaging"'
    with ZipFile(path, "w", compression=method) as archive:
        archive.writestr("mimetype", "application/vnd.adobe.indesign-idml-package", compress_type=ZIP_STORED)
        archive.writestr("designmap.xml", f'<Document {ns}><idPkg:Spread src="Spreads/Spread_1.xml"/>'
                         '<idPkg:Story src="Stories/Story_a.xml"/></Document>')
        archive.writestr("Stories/Story_a.xml", f'<idPkg:Story {ns}><Story Self="a"><ParagraphStyleRange>'
                         '<CharacterStyleRange PointSize="14" FontStyle="Bold"><Content>Salt &amp; light</Content>'
                         '<Br/><Content>Second paragraph</Content></CharacterStyleRange></ParagraphStyleRange>'
                         '</Story></idPkg:Story>')
        points = "".join(f'<PathPointType Anchor="{x} {y}"/>' for x, y in ((0, 0), (320, 0), (320, 120), (0, 120)))
        archive.writestr("Spreads/Spread_1.xml", f'<idPkg:Spread {ns}><Spread Self="1">'
                         '<Page Self="p1" GeometricBounds="0 0 792 612" ItemTransform="1 0 0 1 -612 -396"/>'
                         '<Page Self="p2" GeometricBounds="0 0 792 612" ItemTransform="1 0 0 1 0 -396"/>'
                         '<TextFrame Self="t" ParentStory="a" ItemTransform="1 0 0 1 23 -370">'
                         f'<Properties><PathGeometry><GeometryPathType><PathPointArray>{points}</PathPointArray>'
                         '</GeometryPathType></PathGeometry></Properties></TextFrame></Spread></idPkg:Spread>')


@unittest.skipUnless((DIR / "Tideline.pdf").exists(), "Run Layout workspace tests first")
class Publication(unittest.TestCase):
    def test_pages(self):
        self.assertEqual((DIR / "Tideline.rlayout").read_bytes()[:13], b"RenARTLayout\x01")
        for name in ["Tideline", "Tideline-Bleed", "Tideline-Raster"]:
            raw = (DIR / (name + ".pdf")).read_bytes()
            self.assertEqual(raw.count(b"/Type /Page "), 3)
            self.assertIn(b"/Count 3", raw)
            xref = int(re.search(rb"startxref\n(\d+)\n%%EOF", raw).group(1))
            self.assertEqual(raw[xref:xref+4], b"xref")
            positions = re.findall(rb"^(\d{10}) 00000 n ", raw[xref:], re.M)
            self.assertGreater(len(positions), 12)
            for i, offset in enumerate(positions, 1):
                self.assertTrue(raw.startswith(f"{i} 0 obj\n".encode(), int(offset)))
            if name.endswith("Bleed"):
                self.assertIn(b"/TrimBox [9.0000 9.0000 621.0000 801.0000]", raw)
            else:
                self.assertIn(b"/MediaBox [0 0 612.0000 792.0000]", raw)
            if not name.endswith("Raster"):
                self.assertIn(b"(TIDELINE) Tj", raw)
                self.assertEqual(raw.count(b"/Subtype /Image "), 2)
                self.assertLess(raw.index(b"The first wave"), raw.index(b"The picture I kept"))

    @unittest.skipUnless(EXE.is_file() and os.name == "nt", "Requires Windows release binary")
    def test_idml(self):
        with tempfile.TemporaryDirectory() as tmp:
            for method in (ZIP_STORED, ZIP_DEFLATED):
                p = Path(tmp) / f"Small book {method}.idml"
                fixture(p, method)
                dest = p.with_suffix(".pdf")
                subprocess.run([EXE, "--render", p, dest], check=True, timeout=30)
                data = dest.read_bytes()
                self.assertIn(b"/Count 2", data)
                self.assertIn(b"/F1 14.0000 Tf", data)
                self.assertIn(b"23.0000 37.2000 Tm (Salt & light) Tj", data)
                self.assertIn(b"(Second paragraph) Tj", data)
                self.assertGreater(data.index(b"Salt & light"), data.index(b"/Type /Page "))
