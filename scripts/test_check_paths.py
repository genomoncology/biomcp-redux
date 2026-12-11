"""Check that a change's paths choose its checks by scripts/check-paths.json (1453)."""
import contextlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
import check_paths  # noqa: E402
import landing_gate  # noqa: E402

RULES = json.loads((ROOT / check_paths.MAP).read_text())
HANDOFF = (*landing_gate.HANDOFF_PRECHECKS, *(stage for stage, at in landing_gate.LANDING if at))
LANDING = tuple(stage for stage, _ in landing_gate.LANDING)


def quiet(function, *args):
    with contextlib.redirect_stdout(io.StringIO()):
        return function(*args)


class Rules(unittest.TestCase):
    def test_every_check_the_map_names_is_a_gate_stage(self):
        known = {*LANDING, *landing_gate.HANDOFF_PRECHECKS, 'reach-check', landing_gate.DOCS_TESTS, check_paths.EVERYTHING}
        for group, members in RULES['groups'].items():
            self.assertEqual(set(members) - known, set(), group)
        for rule in RULES['rules']:
            for check in rule['checks']:
                kind = check.partition(':')[0]
                self.assertTrue(check in known or check in RULES['groups'] or kind in ('cases-in', 'cases-using'),
                                f"{rule['why']}: unknown check {check}")

    def test_a_path_no_rule_matches_runs_everything(self):
        for path in ('crates/biomcp-types/src/lib.rs', 'crates/biomcp-adapters/src/lib.rs', 'Makefile',
                     'scripts/check-paths.json', 'tests/replies/gene/main/hgnc/a.json', 'skills/SKILL.md'):
            self.assertIsNone(check_paths.checks([path], RULES), path)
        # One unmatched path among narrow ones still runs everything.
        self.assertIsNone(check_paths.checks(['sdlc/tickets/1-a.md', 'release/install.sh'], RULES))

    def test_plans_and_docs_run_no_build_at_handoff(self):
        self.assertEqual(check_paths.checks(['sdlc/tickets/1453-a.md', 'sdlc/records/a.md'], RULES), set())
        self.assertEqual(check_paths.checks(['docs/cautions.md'], RULES), {'first-read-check', 'docs-tests'})
        for path in ('sdlc/features.md', 'docs/reference/commands.md', 'crates/biomcp-adapters/src/mapped/a.rs'):
            self.assertIsNone(check_paths.checks([path], RULES), path)

    def test_the_site_and_the_text_it_generates_pages_from_run_the_site_build(self):
        for path in ('site/src/data/source-cautions.md', 'README.md', 'docs/upgrade.md',
                     'sdlc/planning/upgrade.md', 'crates/biomcp-adapters/src/hpa/decl.rs'):
            self.assertIn('site-build', check_paths.checks([path], RULES), path)

    def test_one_adapter_runs_its_cases_the_lints_and_the_guards(self):
        chosen = check_paths.checks(['crates/biomcp-adapters/src/hpa/map.rs'], RULES)
        self.assertLessEqual({*RULES['groups']['rust'], 'cases-using:hpa', 'site-build'}, chosen)
        self.assertNotIn('cases', chosen)
        self.assertIn('reach-check', check_paths.checks(['crates/biomcp-adapters/src/civic/mod.rs'], RULES))
        # The program embeds case calls as help examples, so a case change runs every case and the site.
        chosen = check_paths.checks(['tests/cases/gene/braf.yaml'], RULES)
        self.assertLessEqual({'cases', 'site-build'}, chosen)
        self.assertEqual(quiet(check_paths.split, chosen, RULES)[1], None)


class Cases(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(temporary.name)
        check_paths.replay_folders.cache_clear()
        files = {
            'tests/cases/gene/hpa.yaml': '{"steps": [{"run": ["get", "gene", "BRAF", "--source", "hpa"]}]}',
            'tests/cases/gene/replayed.yaml': 'replay: gene/main\nsteps: []\n',
            'tests/cases/drug/label.yaml': '{"replay": "drug/label", "steps": []}',
            'tests/cases/trial/indented.yaml': '{\n  "replay": "trial/x",\n  "steps": []\n}',
            'tests/cases/variant/allele.yaml': '{"expect": {"/sources/0/source": "car"}}',
            'tests/cases/schema/words.yaml': '{"run": ["schema"], "note": "emails"}',
            'tests/replies/gene/main/clingen/a.json': '{}',
            'tests/replies/drug/label/openfda-label/b.json': '{}',
            'tests/replies/trial/x/ctgov/c.json': '{}',
            'tests/cases/local/corroborated.yaml': '{"steps": [{"run": ["get", "variant", "x", "--source", "myvariant"]}]}',
            'crates/biomcp-adapters/src/clinvar/mod.rs': 'pub fn reference_agrees() {}',
            'crates/biomcp-adapters/src/myvariant/corroboration.rs': 'crate::clinvar::reference_agrees();',
            'crates/biomcp-adapters/src/decl/mod.rs': 'use crate::clinvar::DECL;',
            'crates/biomcp-adapters/src/hpa/decl.rs': 'use crate::decl::SourceDecl;',
        }
        for name, text in files.items():
            Path(name).parent.mkdir(parents=True, exist_ok=True)
            Path(name).write_text(text)

    def test_case_folders_come_from_case_text_and_replay_folders(self):
        def filters(*checks):
            return check_paths.split(set(checks), RULES)
        protocol = check_paths.PROTOCOL
        # A narrowed run also runs every protocol trial, which no case folder filter selects.
        self.assertEqual(filters('cases-using:hpa'), ({'cases'}, ['/gene/', protocol]))
        self.assertEqual(filters('cases-using:clingen'), ({'cases'}, ['/gene/', protocol]))
        self.assertEqual(filters('cases-using:openfda_label'), ({'cases'}, ['/drug/', protocol]))
        self.assertEqual(filters('cases-using:allele_registry'), ({'cases'}, ['/variant/', protocol]))
        self.assertEqual(filters('cases-using:ctgov'), ({'cases'}, ['/trial/', protocol]))
        # A source name inside a longer word, as ema inside schema, selects nothing.
        self.assertEqual(filters('cases-using:ema', 'fmt'), ({'cases', 'fmt'}, None))
        self.assertEqual(filters('cases-in:drug', 'cases-using:hpa'), ({'cases'}, ['/drug/', '/gene/', protocol]))
        self.assertEqual(filters('cases-in:drug', 'cases'), ({'cases'}, None))
        self.assertEqual(filters('fmt'), ({'fmt'}, []))

    def test_an_adapter_selects_the_cases_of_adapters_that_call_its_code(self):
        check_paths.adapter_text.cache_clear()
        # myvariant calls clinvar; the shared decl module does too, but that pulls in no other adapter.
        self.assertEqual(check_paths.users('clinvar', RULES), {'clinvar', 'myvariant'})
        self.assertEqual(check_paths.split({'cases-using:clinvar'}, RULES),
                         ({'cases'}, ['/local/', check_paths.PROTOCOL]))
        self.assertEqual(check_paths.users('myvariant', RULES), {'myvariant'})


class Stages(unittest.TestCase):
    def setUp(self):
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(ROOT)

    def test_everything_runs_when_no_path_narrows(self):
        self.assertEqual([stage for stage, _ in landing_gate.chosen(LANDING, True, None, None)], list(LANDING))
        self.assertEqual([stage for stage, _ in landing_gate.chosen(HANDOFF, False, None, None)],
                         [landing_gate.DOCS, landing_gate.DOCS_TESTS, *HANDOFF])
        self.assertIn('site-build', HANDOFF)

    def test_narrow_changes_run_their_stages_and_the_cheap_checks_always_run(self):
        def run(paths, listed, landing):
            stages, filters = quiet(check_paths.select, paths)
            return landing_gate.chosen(listed, landing, stages, filters)
        self.assertEqual(run(['sdlc/tickets/1-a.md'], HANDOFF, False), [('docs-text-check', []), ('secrets', [])])
        self.assertEqual(run(['docs/cautions.md'], HANDOFF, False),
                         [('docs-text-check', []), ('docs-tests', []), ('secrets', [])])
        self.assertEqual([stage for stage, _ in run(['docs/cautions.md'], LANDING, True)],
                         ['docs-text-check', 'docs-tests', 'rights', 'audit', 'secrets', 'first-read-check'])
        self.assertEqual([stage for stage, _ in run(['site/src/data/source-cautions.md'], HANDOFF, False)],
                         ['docs-text-check', 'docs-tests', 'secrets', 'site-build'])
        # A ratchet input at landing runs pre-job, which holds the ratchets and the docs check.
        self.assertEqual([stage for stage, _ in run(['sdlc/planning/architecture.md'], LANDING, True)],
                         ['rights', 'audit', 'secrets', 'pre-job', 'site-build'])
        adapter = dict(run(['crates/biomcp-adapters/src/civic/mod.rs'], HANDOFF, False))
        self.assertEqual(list(adapter), ['docs-text-check', 'fmt', 'ratchets', 'lint-workspace', 'lint-tools', 'secrets',
                                         'cases', 'changed-tool-proofs', 'changed-library-tests', 'site-build'])
        self.assertEqual(len(adapter['cases']), 1)
        self.assertRegex(adapter['cases'][0], r'^CASE_FILTERS=(/[\w-]+/ )+--skip=\.yaml$')
        self.assertIn('/variant/', adapter['cases'][0])
        landing = [stage for stage, _ in run(['crates/biomcp-adapters/src/civic/mod.rs'], LANDING, True)]
        self.assertEqual(landing, [*LANDING[:LANDING.index('cases') + 1], 'reach-check',
                                   *LANDING[LANDING.index('cases') + 1:]])


class Branch(unittest.TestCase):
    def test_the_change_is_head_against_its_merge_base(self):
        with tempfile.TemporaryDirectory() as temporary:
            env = {**os.environ, 'GIT_CONFIG_NOSYSTEM': '1', 'HOME': temporary}
            def git(*args):
                subprocess.run(['git', *args], cwd=temporary, env=env, check=True, capture_output=True)
            def commit(path):
                (Path(temporary) / path).parent.mkdir(parents=True, exist_ok=True)
                (Path(temporary) / path).write_text(path)
                git('add', '.'); git('commit', '-qm', 'Change ' + path)
            git('init', '-q', '-b', 'main')
            git('config', 'user.name', 'Fixture'); git('config', 'user.email', 'fixture@example.invalid')
            commit('README.md')
            git('checkout', '-qb', 'ticket')
            self.addCleanup(os.chdir, os.getcwd())
            self.addCleanup(os.environ.pop, 'CHECK_PATHS_BASE', None)
            os.chdir(temporary)
            # HEAD on its base, as main is at release, and a missing base both run everything.
            for ref in ('main', 'refs/heads/no-such-base'):
                os.environ['CHECK_PATHS_BASE'] = ref
                self.assertIsNone(quiet(check_paths.changed)[1], ref)
            # A branch whose commits undo each other changes nothing, which more likely means a wrong base.
            os.environ['CHECK_PATHS_BASE'] = 'main'
            commit('docs/undone.md'); git('rm', '-q', 'docs/undone.md'); git('commit', '-qm', 'Undo')
            self.assertIsNone(quiet(check_paths.changed)[1])
            commit('docs/a.md')
            # A later change on main is not the branch's.
            git('checkout', '-q', 'main'); commit('site/b.md'); git('checkout', '-q', 'ticket')
            commit('crates/biomcp-adapters/src/hpa/map.rs')
            os.environ['CHECK_PATHS_BASE'] = 'main'
            self.assertEqual(sorted(quiet(check_paths.changed)[1]),
                             ['crates/biomcp-adapters/src/hpa/map.rs', 'docs/a.md'])


if __name__ == '__main__':
    unittest.main()
