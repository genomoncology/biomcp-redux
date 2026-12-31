"""The drug table's joins and refusals, on records cut from the publishers' files of December 2026."""
import datetime
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
import drug_table
import drug_table_sources

RECORDS = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
DAY = (2026, 12, 25, 0, 0, 0)


def archive(path, members):
    with zipfile.ZipFile(path, "w") as target:
        for name, text in members.items():
            target.writestr(zipfile.ZipInfo(name, DAY), text)


def folder(root):
    def path(source):
        return root / drug_table.FILES[source][0]
    for source in ("substances", "ndc", "drugsfda"):
        archive(path(source), {"data.json": json.dumps({"meta": {"last_updated": "2026-12-25"}, "results": RECORDS[source]})})
    path("ema").write_text(json.dumps({"meta": {"timestamp": "2026-12-25T06:00:00Z"}, "data": RECORDS["ema"]}))
    archive(path("rxnorm"), {f"rrf/{name}.RRF": "\n".join(lines) + "\n" for name, lines in RECORDS["rxnorm"].items()})
    archive(path("ncit"), {"Thesaurus.txt": "\n".join(RECORDS["ncit"]) + "\n"})
    path("uniprot").write_text(json.dumps({"date": "2026-12-25", "proteins": RECORDS["uniprot"]}))
    return root


class DrugTable(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.temp.cleanup)
        cls.sources = drug_table.Sources(folder(Path(cls.temp.name)))
        cls.joins = drug_table.Joins(cls.sources)
        cls.names = drug_table.Names(cls.sources, cls.joins)
        cls.text = drug_table.text(cls.sources, cls.joins, cls.names)

    def means(self, name):
        def shown(item):
            return (self.sources.substances.get(item) or self.sources.ncit[item])["name"].lower()
        return {" + ".join(sorted({shown(self.joins.drug(item)) if item else "=" + words for item, words in parts})): how
                for how, parts in self.names.rows(drug_table.norm(name))}

    def test_a_form_joins_its_drug_and_the_table_says_who_joined_them(self):
        self.assertEqual(self.means("perindopril erbumine").keys(), {"perindopril"})
        self.assertIn("Perindopril erbumine -> Perindopril", drug_table.read(self.text)["joins"])

    def test_a_join_that_another_source_contradicts_is_refused(self):
        for name, parent, why in (("isosorbide mononitrate", "isosorbide", "FDA active part"),
                                  ("sodium iodide i-131", "sodium iodide", "FDA isotope"),
                                  ("diamorphine", "morphine", "WHO ATC")):
            with self.subTest(name):
                self.assertEqual(self.means(name).keys(), {name})
                unii, = self.sources.official[drug_table.norm(name)][drug_table.spelling(name)]
                refused, said = self.joins.apart[unii]
                self.assertEqual((self.sources.substances[refused]["name"].lower(), said), (parent, why))

    def test_a_conjugate_is_not_its_antibody(self):
        # RxNorm calls it a form of trastuzumab; its product's label carries the conjugate's number.
        for name in ("Enhertu", "fam-trastuzumab deruxtecan-nxki"):
            self.assertEqual(self.means(name).keys(), {"trastuzumab deruxtecan"}, name)

    def test_sources_that_disagree_are_both_heard(self):
        self.assertEqual(self.means("MMF"), {"monomethyl fumarate": "c", "mycophenolate mofetil": "n"})

    def test_a_kit_whose_contents_only_ema_names_is_partial(self):
        self.assertEqual(self.means("HyQvia"), {"human immunoglobulin g": "E!"})

    def test_a_target_is_a_protein_and_a_group_has_members(self):
        self.assertEqual(self.means("KRAS"), {"gtpase kras": "t"})
        insulin, = (item for _, parts in self.names.rows("insulin") for item, _ in parts)
        self.assertIn("C47564", self.names.members(insulin))

    def test_a_uniprot_number_must_fit_its_targets_name(self):
        rows = {row[0]: row for row in (line.split("\t") for line in self.text.split("\n"))}
        self.assertEqual(rows["Q250P2D9Y8"][6], "P01116")
        names, glucagon = {"GLP-1 RECEPTOR", "GLUCAGON-LIKE PEPTIDE 1 RECEPTOR"}, RECORDS["uniprot"]["P01275"]
        self.assertFalse(drug_table.fits(names, glucagon))

    def test_a_name_only_a_licensed_book_gives_stays_out(self):
        kept = {drug_table.norm(drug_table_sources.clean(name["name"])) for record in RECORDS["substances"]
                for name in record["names"] if not name["name"].endswith(tuple(f"[{book}]" for book in drug_table_sources.LICENSED))}
        booked = {drug_table.norm(drug_table_sources.clean(name["name"])) for record in RECORDS["substances"]
                  for name in record["names"]} - kept
        self.assertTrue(booked, "the records hold such a name")
        self.assertFalse({name for name in booked if any(kind != "n" for _, kind in self.sources.names.get(name, ()))})

    def test_the_same_files_give_the_same_table(self):
        with tempfile.TemporaryDirectory() as again:
            sources = drug_table.Sources(folder(Path(again)))
            joins = drug_table.Joins(sources)
            self.assertEqual(self.text, drug_table.text(sources, joins, drug_table.Names(sources, joins)))

    def test_changes_name_what_came_and_went(self):
        old = drug_table.read(self.text)
        new = json.loads(json.dumps(old))
        del new["names"]["kras"], new["joins"]["Perindopril erbumine -> Perindopril"]
        shown = "\n".join(drug_table.changes(old, new))
        self.assertIn("names gone: 1  kras", shown)
        self.assertIn("joins gone: 1  Perindopril erbumine -> Perindopril", shown)

    def test_the_release_check_stops_on_an_old_source(self):
        oldest = datetime.date.fromisoformat(min(date for date, _ in drug_table.shipped_sources().values()))
        for days, code in ((drug_table.OLDEST_DAYS, 0), (drug_table.OLDEST_DAYS + 1, 1)):
            day = (oldest + datetime.timedelta(days=days)).isoformat()
            run = subprocess.run([sys.executable, drug_table.__file__, "check", "--today", day], capture_output=True, text=True)
            self.assertEqual(run.returncode, code, run.stderr)


if __name__ == "__main__":
    unittest.main()
