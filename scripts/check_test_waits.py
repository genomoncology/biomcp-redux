"""Require a shared machine wait or a recorded reason for a fixed test limit."""

import argparse
from collections import Counter
from os import fsdecode
from pathlib import Path
import re
import subprocess
import sys

from cache_process_load import checks
from check_python_test_waits import python_sites
from check_rust_test_waits import rust_sites, test_modules

ROOT = Path(__file__).resolve().parents[1]
AUDIT = ROOT / 'scripts/test_wait_audit.tsv'
SOURCE_PATTERNS = (
    'crates/**/*.rs',
    'release/**/*.py', 'scripts/**/*.py', 'tests/**/*.py',
    'tests/cases/**/*.yaml', 'tests/cases/**/*.yml',
)

# Cases use YAML block keys and JSON flow keys. Capture values without matching
# descriptions that merely mention a budget or a command.
CASE_LIMIT = re.compile(
    r'(?:^\s*|[,{]\s*)["\']?((?:command_timeout|sync_timeout|transcript_fit|mcp_queue_wait|pdf_slot_wait|'
    r'auto_sync_retry|hosted_bundle_recheck|hosted_bundle_refresh_interval)_seconds)'
    r'["\']?\s*:\s*([\d.]+)'
)
CASE_INLINE_OPTION = re.compile(r'(--(?:timeout|max-time|deadline|time-limit))=([0-9.]+)')
CASE_BLOCK_OPTION = re.compile(r'^\s*-\s*["\']?(--(?:timeout|max-time|deadline|time-limit))["\']?\s*$')
CASE_BLOCK_VALUE = re.compile(r'^\s*-\s*["\']?([0-9.]+)["\']?\s*$')
CASE_OPTION = re.compile(r'["\'](--(?:timeout|max-time|deadline|time-limit))["\']\s*,\s*["\']?([\d.]+)')


def case_sites(content):
    lines = content.splitlines()
    for line, source in enumerate(lines, 1):
        if source.lstrip().startswith('#'):
            continue
        if line < len(lines) and (option := CASE_BLOCK_OPTION.match(source)):
            if value := CASE_BLOCK_VALUE.match(lines[line]):
                yield line, 'fixed', f'{option[1]} {value[1]}'
        for pattern in (CASE_LIMIT, CASE_OPTION, CASE_INLINE_OPTION):
            for match in pattern.finditer(source):
                yield line, 'fixed', ' '.join(match.groups())


def project_files(root):
    listing = subprocess.check_output([
        'git', '-C', str(root), 'ls-files', '-z', '--cached', '--others', '--exclude-standard',
        '--', *(f':(glob){pattern}' for pattern in SOURCE_PATTERNS),
        ':(glob,exclude)**/.venv/**',
    ])
    paths = {root / fsdecode(name) for name in listing.split(b'\0') if name}
    return sorted(path for path in paths if path.is_file())


def sites(root):
    paths = project_files(root)
    rust_sources = {path: path.read_text(encoding='utf-8') for path in paths if path.suffix == '.rs'}
    external_tests = {test for path, source in rust_sources.items()
                      for test in test_modules(path, source)}
    for path in paths:
        relative = path.relative_to(root).as_posix()
        if relative in {'scripts/check_test_waits.py', 'scripts/check_rust_test_waits.py',
                        'scripts/check_python_test_waits.py'}:
            continue
        if path.suffix == '.rs':
            found = rust_sites(relative, rust_sources[path], external=path in external_tests)
        elif path.suffix == '.py':
            found = python_sites(path.read_text(encoding='utf-8'))
        else:
            found = case_sites(path.read_text(encoding='utf-8'))
        for number, category, expression in found:
            yield relative, number, category, expression


def audit_entries(path):
    for line in path.read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            filename, count, expression, reason = line.split('\t')
            yield (filename, expression), int(count), reason


def read_audit(path, catalog):
    recorded = {}
    for key, count, reason in audit_entries(path):
        name, expression = key
        if key in recorded:
            raise ValueError(f'{name}: duplicate timing audit entry: {expression}')
        category, separator, explanation = reason.partition(': ')
        if not separator or not explanation or count < 1:
            raise ValueError(f'{name}: missing timing classification and reason: {expression}')
        if category.startswith('product '):
            selectors = category.removeprefix('product ').split()
            unknown = sorted(set(selectors) - catalog.keys())
            if not selectors or unknown:
                raise ValueError(f'{name}: missing stress checks: {", ".join(unknown)}')
        elif category not in {'machine forwarded', 'fixture', 'poll', 'tool policy', 'virtual'}:
            raise ValueError(f'{name}: invalid timing classification: {category}')
        recorded[key] = count, reason
    return recorded


def check(root, recorded, show_audit):
    remaining = Counter({key: count for key, (count, _) in recorded.items()})
    failures = []
    if show_audit:
        print('Source\tClass\tExpression\tReason')
    for path, line, category, expression in sites(root):
        key = path, expression
        if category == 'machine':
            reason = 'Harness wait scaled by the shared helper'
        elif category == 'virtual':
            reason = 'Fixture value sets timing on the recorded source exchange'
        elif remaining[key] > 0:
            remaining[key] -= 1
            reason = recorded[key][1]
            category = reason.partition(':')[0]
        else:
            failures.append(f'{path}:{line}: classify fixed test limit or use machine_wait: {expression}')
            reason = 'UNCLASSIFIED'
        if show_audit:
            print(f'{path}:{line}\t{category}\t{expression}\t{reason}')
    failures.extend(f'{path}: remove stale timing audit entry: {expression}'
                    for (path, expression), count in remaining.items() if count > 0)
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--audit', action='store_true', help='print timing sites with current source line numbers')
    args = parser.parse_args()
    failures = check(ROOT, read_audit(AUDIT, checks()), args.audit)
    if failures:
        print('\n'.join(failures), file=sys.stderr)
    return bool(failures)


if __name__ == '__main__':
    sys.exit(main())
