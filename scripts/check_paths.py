"""Choose the checks a change needs from the paths it changed, by scripts/check-paths.json (1453).

The handoff check and the landing gate (scripts/landing_gate.py) run only the stages these
checks name, and only the case folders they name. The change is HEAD against its merge base
with origin/main (CHECK_PATHS_BASE overrides the ref), as changed-library-tests reads it. With
no base, when HEAD is the base itself, as main is at release, or when no path differs from the
base, everything runs; so does a change to a path no rule matches. The full suite ignores this file.

python3 scripts/check_paths.py [PATH...] prints what the branch, or the paths given, select.
"""
import functools
import json
import os
from pathlib import Path
import re
import subprocess
import sys

MAP = 'scripts/check-paths.json'
EVERYTHING = 'all'
CASES = Path('tests/cases')
REPLIES = Path('tests/replies')
ADAPTERS = Path('crates/biomcp-adapters/src')
# Every Rust protocol trial in the case runner: no trial name but a YAML case's holds .yaml.
PROTOCOL = '--skip=.yaml'
REPLAY = re.compile(r'(?:^|[{,\s])"?replay"?\s*:\s*"?([^"\s,}]+)', re.M)


@functools.lru_cache(maxsize=None)
def pattern(glob):
    """A rule path as a regular expression: ** any characters, * and ? within a folder, {name} one folder."""
    parts = []
    for token in re.split(r'(\*\*|\*|\?|\{\w+\})', glob):
        if token == '**':
            parts.append('.*')
        elif token == '*':
            parts.append('[^/]*')
        elif token == '?':
            parts.append('[^/]')
        elif re.fullmatch(r'\{\w+\}', token):
            parts.append(f'(?P<{token[1:-1]}>[^/]+)')
        else:
            parts.append(re.escape(token))
    return re.compile(''.join(parts))


def checks(paths, rules):
    """The checks the paths select, or None when one path matches no rule or a rule names all."""
    chosen = set()
    for path in paths:
        matched = False
        for rule in rules['rules']:
            for glob in rule['paths']:
                found = pattern(glob).fullmatch(path)
                if found:
                    matched = True
                    for check in rule['checks']:
                        check = check.format(**found.groupdict())
                        chosen.update(rules.get('groups', {}).get(check, [check]))
        if not matched:
            return None
    return None if EVERYTHING in chosen else chosen


@functools.lru_cache(maxsize=None)
def replay_folders(replay):
    """Every folder name under one replay folder; each source's recorded replies sit in a folder named for it."""
    return '\n'.join(name for _, folders, _ in os.walk(REPLIES / replay) for name in folders)


def folders_using(names):
    """Top case folders holding a case that names one of the source names, in its text or its replay folders."""
    word = re.compile('(?<![A-Za-z0-9_])(?:' + '|'.join(map(re.escape, names)) + ')(?![A-Za-z0-9_])')
    found = set()
    for case in sorted(CASES.rglob('*')):
        parts = case.relative_to(CASES).parts
        if len(parts) < 2 or not case.is_file() or parts[0] in found:
            continue
        text = case.read_text(errors='replace')
        if word.search(text + '\n' + '\n'.join(replay_folders(name) for name in REPLAY.findall(text))):
            found.add(parts[0])
    return found


@functools.lru_cache(maxsize=None)
def adapter_text(folder):
    return '\n'.join(path.read_text(errors='replace') for path in sorted((ADAPTERS / folder).rglob('*.rs')))


def users(adapter, rules):
    """The adapter and every adapter folder whose code calls into it, directly or through another.

    A change to one adapter can break the cases of another that calls its code, as myvariant
    calls clinvar's. Shared modules, whose change runs everything, are left out: the cases they
    serve fetch from, and so name, the sources they call.
    """
    folders = sorted(path.name for path in ADAPTERS.iterdir() if path.is_dir()) if ADAPTERS.is_dir() else []
    folders = [name for name in folders if checks([f'{ADAPTERS.as_posix()}/{name}/mod.rs'], rules) is not None]
    found, pending = {adapter}, [adapter]
    while pending:
        calls = re.compile(rf'\b(?:crate|super)::{re.escape(pending.pop())}\b')
        for name in folders:
            if name not in found and calls.search(adapter_text(name)):
                found.add(name)
                pending.append(name)
    return found


def split(chosen, rules):
    """(stages, case filters): filters is None when every case runs, else case runner selectors.

    A narrowed run has one trial-name filter per case folder and runs every protocol trial,
    since those trials are named for their feature, not for a case folder.
    """
    stages, filters, every = set(), set(), False
    for check in chosen:
        kind, _, value = check.partition(':')
        if kind == 'cases-in':
            filters.add(value)
        elif kind == 'cases-using':
            names = [name for adapter in sorted(users(value, rules))
                     for name in rules.get('sourceNames', {}).get(adapter, []) + [adapter, adapter.replace('_', '-')]]
            folders = folders_using(names)
            filters |= folders
            every = every or not folders
        elif check == 'cases':
            every = True
        else:
            stages.add(check)
            continue
        stages.add('cases')
    # A case's trial name is its feature, then its path under tests/cases/.
    if every:
        return stages, None
    return stages, [*sorted(f'/{folder}/' for folder in filters), *([PROTOCOL] if filters else [])]


def git(*args):
    return subprocess.run(['git', *args], check=True, capture_output=True).stdout


def changed():
    """(base, paths): the branch's changed paths, or None when no base narrows them."""
    ref = os.environ.get('CHECK_PATHS_BASE', 'origin/main')
    try:
        base = git('merge-base', 'HEAD', ref).decode().strip()
        if base == git('rev-parse', 'HEAD').decode().strip():
            print(f'check-paths: HEAD is {ref} itself, so no branch narrows the checks', flush=True)
            return base, None
        # NUL-separated names keep non-ASCII paths unquoted; no rename detection, so a
        # rename names both paths and a partial clone fetches no file contents.
        listed = git('diff', '-z', '--name-only', '--no-renames', base, 'HEAD')
    except subprocess.CalledProcessError as error:
        print(f'check-paths: no base from {ref} ({os.fsdecode(error.stderr or b"").strip()})', flush=True)
        return 'none', None
    paths = [os.fsdecode(path) for path in listed.split(b'\0') if path]
    if not paths:
        # A branch that changes nothing against its base is more likely a wrong base than a no-op.
        print(f'check-paths: no path differs from {ref}, so no branch narrows the checks', flush=True)
        return base, None
    return base, paths


def select(paths=None):
    """(stages, case filters) for the branch, or for the paths given; stages is None for everything."""
    base = 'given'
    if paths is None:
        base, paths = changed()
    rules = json.loads(Path(MAP).read_text())
    chosen = None if paths is None else checks(paths, rules)
    stages, filters = (None, None) if chosen is None else split(chosen, rules)
    shown = 'all' if stages is None else ','.join(sorted(stages)) or 'none'
    cases = 'all' if filters is None else ','.join(filters) or 'none'
    print(f'check-paths base={base} paths={"none" if paths is None else len(paths)} '
          f'checks={shown} cases={cases}', flush=True)
    return stages, filters


if __name__ == '__main__':
    select(sys.argv[1:] or None)
