"""The weekly job fails with the source and class when measured reach drops."""
from contextlib import redirect_stdout
from io import StringIO
import unittest
from unittest.mock import patch

from reach_census_common import CensusError, Measurement
import reach_census_providers as providers
from weekly_reach_census import run


class ScopeRefusingCensus:
    """Answers like the binary: an out-of-scope protein is a usage refusal (exit 2)."""

    def __init__(self, reviewed):
        self.reviewed = reviewed

    def native(self, url, params):
        rows = [{"primaryAccession": f"{params['query']}-{index}"} for index in range(3)]
        return {"results": rows}, {"x-total-results": "3"}

    def reply(self, args, record=False, allow_usage=False):
        accession = args[-1]
        if accession.startswith(self.reviewed):
            return {"status": "complete", "result": {"items": [
                {"header": {"protein": {"accession": accession}}}]}}
        if not allow_usage:
            raise CensusError("BioMCP rejected census arguments")
        return {"status": "usage", "error": {"code": "usage.arguments"}}


class WeeklyReachCensusTest(unittest.TestCase):
    def test_same_floor_passes_then_lower_reach_names_the_class(self):
        floors = {"example": {"rare records": [3, 4]}}
        measured = Measurement(total=40, reached=3, sampled=4)

        def provider(_):
            yield "rare records", measured

        output = StringIO()
        with patch.dict("weekly_reach_census.SOURCES", example=provider), redirect_stdout(output):
            self.assertEqual(run(None, ["example"], floors), 0)
            measured = Measurement(total=40, reached=2, sampled=4)
            self.assertEqual(run(None, ["example"], floors), 1)

        self.assertIn("FAIL example/rare records: reached 2/4, below floor 3/4",
                      output.getvalue())

    def test_out_of_scope_protein_refusal_counts_as_unreached(self):
        census = ScopeRefusingCensus("reviewed:true")
        measured = dict(providers.uniprot(census))

        self.assertEqual(sorted(measured), ["mouse", "reviewed-human",
                                            "reviewed-human-no-gene", "unreviewed-human"])
        self.assertEqual(measured["reviewed-human"], Measurement(3, 3, 3))
        self.assertEqual(measured["reviewed-human-no-gene"], Measurement(3, 3, 3))
        self.assertEqual(measured["unreviewed-human"], Measurement(3, 0, 3))
        self.assertEqual(measured["mouse"], Measurement(3, 0, 3))

    def test_population_miss_names_its_stage(self):
        class Census:
            def native(self, url, params, headers, payload):
                rows = [{"variant_id": "X-10-CT-C", "exome": {"ac": 1}, "genome": None}]
                return {"data": {"gene": {"variants": rows}}}, {}

            def reply(self, args):
                return {"status": "complete", "sources": [{"source": "gnomad", "state": "ok"}],
                        "result": {"population": {"state": "empty", "source": "gnomad"}}}

        output = StringIO()
        with redirect_stdout(output):
            measured = dict(providers.gnomad(Census()))

        self.assertEqual(measured["sex-chromosome/other-small-variant/exome-only"],
                         Measurement(1, 0, 1))
        self.assertIn('"miss": "X-10-CT-C", "status": "complete", "section": "empty"',
                      output.getvalue())


if __name__ == "__main__":
    unittest.main()
