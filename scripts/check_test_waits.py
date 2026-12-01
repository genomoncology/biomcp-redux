"""Require a shared machine wait or a recorded reason for a fixed test limit."""

import argparse
from collections import Counter
from pathlib import Path
import re
import sys

from cache_process_load import checks

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / 'scripts/test_wait_audit.tsv'

# Scan timeout sinks, wall-clock bounds and configured product deadlines. Virtual
# Duration values used for replay, cache ages and test data are not wait sinks.
RUST = re.compile(
    r'\b(?:recv_timeout|wait_timeout|wait_deadline|set_read_timeout|set_write_timeout|'
    r'connect_timeout|with_reply_timeout|park_timeout|sleep|sleep_until|timeout_at|'
    r'(?:time::)?timeout|Deadline::start|Cancellation::with_budget)\s*\(\s*(?:Some\(\s*)?(?P<sink>[^\n;]+)'
    r'|(?:Instant::now\(\)|\.elapsed\(\)|\b(?:started|waited|took|\w+_elapsed))\s*'
    r'(?:\+|[<>]=?)\s*(?P<bound>(?:[\w:]+::)?Duration::[^\n;]+|machine_wait\([^\n;]+|[A-Z][A-Z_]+)'
    r'|(?P<helper>\bmachine_wait\([^\n;]+)'
)
PYTHON = re.compile(
    r'\b(?:timeout|read_timeout_seconds)\s*=\s*(?P<sink>[^\n,;)]+)'
    r'|\b(?:time\.sleep|\w+\.settimeout)\(\s*(?P<delay>[^\n;]+)'
    r'|\b\w+\.(?:wait|join)\(\s*(?P<positional>(?:[0-9]|machine_wait\()[^\n;]+)'
    r'|\b(?:time\.monotonic\(\)\s*\+|time\.time\(\)\s*-)\s*(?P<bound>[^\n;]+)'
)
CONFIG = re.compile(
    r'["\']?(?:command_timeout_seconds|sync_timeout_seconds|transcript_fit_seconds|'
    r'mcp_queue_wait_seconds)["\']?\s*:\s*(?P<setting>[^\n,}]+)'
)
TEST_ATTRIBUTE = re.compile(r'^\s*#\[cfg\(.*\btest\b')


def test_regions(path, source):
    """Find integration/support files and test items within library sources."""
    if ('/tests/' in path or path.startswith('crates/biomcp-test-support/')
            or path.endswith(('_tests.rs', '/tests.rs'))):
        return enumerate(source.splitlines(), 1)
    lines = source.splitlines()
    result = []
    active = False
    depth = 0
    for number, line in enumerate(lines, 1):
        if TEST_ATTRIBUTE.match(line) and 'not(test)' not in line:
            active = True
        if active:
            result.append((number, line))
            code = line.split('//', 1)[0]
            depth += code.count('{') - code.count('}')
            if depth <= 0 and ('}' in code or code.rstrip().endswith(';')):
                active = False
    return result


def sites(root):
    paths = list((root / 'crates').rglob('*.rs'))
    paths += [path for folder in ('release', 'scripts', 'tests')
              for path in (root / folder).rglob('*.py')]
    paths += list((root / 'tests/cases').rglob('*.yaml'))
    for path in sorted(paths):
        relative = path.relative_to(root).as_posix()
        if relative == 'scripts/check_test_waits.py':
            continue
        content = path.read_text(encoding='utf-8')
        lines = content.splitlines()
        scanned = test_regions(relative, content) if path.suffix == '.rs' else enumerate(lines, 1)
        for number, line in scanned:
            stripped = line.strip()
            if stripped.startswith(('//', '#', 'def ', 'fn ', 'pub fn ')):
                continue
            if stripped.endswith('(') and number < len(lines):
                stripped += lines[number].strip()
            patterns = {'.rs': (RUST, CONFIG), '.py': (PYTHON,), '.yaml': (CONFIG,)}[path.suffix]
            matches = (match for pattern in patterns for match in pattern.finditer(stripped))
            for match in matches:
                value = next(value for value in match.groupdict().values() if value is not None)
                # A keyword default, mocked value, or custom synthetic-source deadline
                # still needs an audit entry, as does a wait forwarded by a variable.
                if value.strip() in {'None', 'None:', 'None) -> Duration {'} or value.startswith((')', 'Duration::ZERO')):
                    continue
                category = 'machine' if value.lstrip().startswith('machine_wait(') else 'fixed'
                yield relative, number, category, ' '.join(match[0].split())


def audit_entries(path):
    for line in path.read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            filename, count, expression, reason = line.split('\t')
            yield (filename, expression), int(count), reason


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--audit', action='store_true', help='print timing sites with current source line numbers')
    args = parser.parse_args()
    catalog = checks()
    recorded = {}
    for key, count, reason in audit_entries(AUDIT):
        path, expression = key
        if key in recorded:
            raise ValueError(f'{path}: duplicate timing audit entry: {expression}')
        if reason.startswith('product '):
            selectors = reason.partition(':')[0].removeprefix('product ').split()
            unknown = sorted(set(selectors) - catalog.keys())
            if unknown:
                raise ValueError(f'{path}: missing stress checks: {", ".join(unknown)}')
        recorded[key] = count, reason
    remaining = Counter({key: count for key, (count, _) in recorded.items()})
    failures = []
    if args.audit:
        print('Source\tClass\tExpression\tReason')
    for path, line, category, expression in sites(ROOT):
        key = path, expression
        if category == 'machine':
            reason = 'Harness wait scaled by the shared helper'
        elif remaining[key] > 0:
            remaining[key] -= 1
            reason = recorded[key][1]
            category = reason.split(' ', 1)[0].rstrip(':')
        else:
            failures.append(f'{path}:{line}: classify fixed test limit or use machine_wait: {expression}')
            reason = 'UNCLASSIFIED'
        if args.audit:
            print(f'{path}:{line}\t{category}\t{expression}\t{reason}')
    failures.extend(f'{path}: remove stale timing audit entry: {expression}'
                    for (path, expression), count in remaining.items() if count > 0)
    if failures:
        print('\n'.join(failures), file=sys.stderr)
    return bool(failures)


if __name__ == '__main__':
    sys.exit(main())
