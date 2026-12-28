"""Regression checks for versioning and changelog extraction."""
import unittest

from release import is_new, notes


class ReleaseTests(unittest.TestCase):
    def test_first_release(self):
        self.assertTrue(is_new("0.4.1", []))

    def test_version_ordering_is_numeric(self):
        self.assertTrue(is_new("0.4.10", ["v0.4.9", "v0.4.1"]))
        self.assertFalse(is_new("0.4.2", ["v0.4.1", "v0.4.10"]))

    def test_same_version_never_replaces_existing_downloads(self):
        self.assertFalse(is_new("0.4.1", ["v0.4.1"]))

    def test_only_current_entry_is_published(self):
        changelog = "# History\n\n## 0.4.2 — 2026-12-28\n\n### Added\n\nNew.\n\n## 0.4.1 — 2026-12-27\n\nOld.\n"
        self.assertEqual(notes(changelog, "0.4.2"), "### Added\n\nNew.\n")

    def test_notes_required_and_dated(self):
        for bad in ("", "## 0.4.1 — 2026-12-28\n\nOld.", "## 0.4.2 — 2026-12-28\n", "## 0.4.2 — bad date\n\nNew."):
            with self.assertRaises(ValueError):
                notes(bad, "0.4.2")
