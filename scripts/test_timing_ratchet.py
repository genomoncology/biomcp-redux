"""A bare limit fails at the actual source line regardless of its spelling."""

from contextlib import contextmanager
from os import devnull
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
import unittest

from check_test_waits import check, read_audit


@contextmanager
def checkout():
    with TemporaryDirectory() as directory:
        root = Path(directory)
        subprocess.run(['git', 'init', '-q', str(root)], check=True)
        subprocess.run(['git', '-C', str(root), 'config', 'core.excludesFile', devnull], check=True)
        yield root


class TimingRatchet(unittest.TestCase):
    def test_git_checkout_audits_project_tests_and_skips_ignored_dependencies(self):
        with checkout() as root:
            interop = root / 'tests/interop'
            dependency = interop / '.venv/lib/python3.13/site-packages/test_dependency.py'
            dependency.parent.mkdir(parents=True)
            ignore = interop / '.gitignore'
            ignore.write_text('/.venv/\n')
            source = 'child.wait(timeout=3)\n'
            dependency.write_text(source)
            self.assertEqual(check(root, {}, False), [])

            project = interop / 'test project.py'
            project.write_text(source)
            failure = 'tests/interop/test project.py:1: classify fixed test limit or use machine_wait: timeout=3'
            self.assertEqual(check(root, {}, False), [failure])

            subprocess.run(['git', '-C', str(root), 'add', '--', str(project)], check=True)
            ignore.write_text('/.venv/\n/test project.py\n')
            self.assertEqual(check(root, {}, False), [failure])

            project.unlink()
            recorded = {('tests/interop/test project.py', 'timeout=3'): (1, 'fixture: intentional')}
            self.assertEqual(check(root, recorded, False),
                             ['tests/interop/test project.py: remove stale timing audit entry: timeout=3'])

    def test_planted_limits_in_rust_python_and_cases_fail_the_ratchet(self):
        samples = {
            'crates/example/src/command.rs': """
fn production() { let _ = fetch.deadline(Duration::from_secs(2)); }
#[cfg(test)]
mod unit {
    fn with_fixed_limit() {
        let _ = fetch.deadline(
            Duration::from_secs(3),
        );
        let _ = fetch.command_deadline(LIMIT);
        let _ = fetch.source_command_deadline(&SPEC, LIMIT);
        let _ = Context { budget: Duration::from_secs(4) };
        let _ = Settings { source_deadlines: [(Source::One, LIMIT)].into() };
        settings.source_deadlines.insert(Source::One, LIMIT);
        let _ = fetch.deadline(machine_wait(Duration::from_secs(5)));
        let _ = Settings {
            source_deadlines: [(Source::One, machine_wait(Duration::from_secs(6)))].into(),
        };
    }
}
#[path = "external.rs"]
#[cfg(all(unix, test))]
#[expect(
    dead_code,
    reason = "test-only fixture",
)]
mod tests;
#[cfg(any(unix, test))]
#[path = "also_production.rs"]
mod also_production;
// #[cfg(test)] must stay a comment.
#[path = "also_production.rs"]
mod also_production_again;
""",
            'crates/example/src/external.rs': 'fn check() { fetch.deadline(Duration::from_secs(1)); }',
            'crates/example/src/also_production.rs': 'fn check() { fetch.deadline(Duration::from_secs(1)); }',
            'release/test_example.py': """
subprocess.run(['biomcp', '--timeout', '7'],
               timeout=8)
child.wait(timeout=machine_wait(9))
subprocess.run(['biomcp', '--timeout=11'])
asyncio.wait(tasks)
settings = {'http': {}, 'pdf_slot_wait_seconds': 4}
case_suite(command, env, root, fixtures, 0.1)
child.communicate(None, 8)
""",
            'tests/cases/example.yaml': """config: {"command_timeout_seconds": 10}
args:
  - --timeout
  - '12'
# An example with {"pdf_slot_wait_seconds": 13} is prose.
other: {"pdf_slot_wait_seconds": 4}
""",
        }
        with checkout() as root:
            for name, source in samples.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(source)
            failures = check(root, {}, False)
        messages = '\n'.join(failures)
        for name, numbers in [
            ('crates/example/src/command.rs', (6, 9, 10, 11, 12, 13)),
            ('crates/example/src/external.rs', (1,)),
            ('release/test_example.py', (2, 3, 5, 7, 8, 9)),
            ('tests/cases/example.yaml', (1, 3, 6)),
        ]:
            for number in numbers:
                self.assertIn(f'{name}:{number}: classify fixed test limit', messages)
        self.assertEqual(len(failures), 16, messages)

    def test_bare_waits_cannot_reuse_one_stress_entry_twice(self):
        with checkout() as root:
            path = root / 'scripts/test_example.py'
            path.parent.mkdir()
            path.write_text('child.wait(timeout=3)\nchild.wait(timeout=3)\n')
            audit = root / 'audit.tsv'
            audit.write_text('scripts/test_example.py\t1\ttimeout=3\tproduct test: forces expiry\n')
            with self.assertRaisesRegex(ValueError, 'missing stress checks'):
                read_audit(audit, {})
            recorded = read_audit(audit, {'test': object()})
            failures = check(root, recorded, False)
        self.assertEqual(len(failures), 1, failures)
        self.assertIn('scripts/test_example.py:2', failures[0])


if __name__ == '__main__':
    unittest.main()
