"""The list of read cBioPortal studies against the catalog recorded on December 8, 2026."""
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/cbioportal_studies.py"
RECORDED = (ROOT / "tests/replies/help-examples/cbioportal"
            / "6a22562d8dcf66701258cac4800e9ad4d5275fdfd1ac5eee038c0e4c9d651085.json")
NEW = ["dsrct_msk_2026", "egc_msk_2026", "mfs_msk_2026", "nsclc_msk_2026", "sclc_uc_2024"]


def run(body, *arguments):
    with tempfile.TemporaryDirectory(prefix="cbioportal-studies-") as scratch:
        catalog = Path(scratch) / "catalog.json"
        catalog.write_text(body, encoding="utf-8")
        return subprocess.run([sys.executable, str(SCRIPT), "--catalog", str(catalog), *arguments],
                              capture_output=True, text=True, check=False)


def module():
    spec = importlib.util.spec_from_file_location("cbioportal_studies", SCRIPT)
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


class Studies(unittest.TestCase):
    def setUp(self):
        self.body = json.loads(RECORDED.read_text(encoding="utf-8"))["exchanges"][0]["body"]["value"]

    def test_the_catalog_shows_the_same_19_and_the_new_studies(self):
        script, studies = module(), json.loads(self.body)
        rows = [line.split("\t") for line in script.RESTRICTIONS.read_text(encoding="utf-8").splitlines()]
        read = script.read_list(studies, "2026-11-06", NEW, "").splitlines()
        self.assertIn("# 551 cBioPortal studies whose descriptions were read, the last on 2026-11-06.", read)
        lines = script.report(studies, set(read), rows)
        self.assertEqual(lines[0], "556 studies; 19 carry a wording that is held back, 19 of the 19 on the list")
        self.assertEqual(lines[1], "5 not read yet")
        self.assertEqual([line.split(",")[0] for line in lines if ", imported 20" in line], NEW)
        self.assertIn("Small Cell Lung Cancer (UC, Nature 2024)", lines)
        self.assertIn("Whole genome and whole exome sequencing of 160 small cell lung cancer tumors "
                      "and their matched normals from 65 patients.", lines)

    def test_every_study_of_the_first_reading_stays_on_the_list(self):
        result = run(self.body)
        self.assertEqual(result.returncode, 0, result.stderr)
        listed = [line.split(",")[0] for line in result.stdout.splitlines() if ", imported 20" in line]
        self.assertLessEqual(set(listed), set(NEW))

    def test_a_catalog_that_holds_nothing_fails(self):
        for body in ("[]", "<html>"):
            self.assertNotEqual(run(body).returncode, 0)

    def test_an_unknown_study_is_not_written_as_unread(self):
        result = run(self.body, "--read-on", "2026-12-08", "--unread", "no_such_study")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("not in the catalog: no_such_study", result.stderr)


if __name__ == "__main__":
    unittest.main()
