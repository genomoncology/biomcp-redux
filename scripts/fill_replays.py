"""Record the replies a recorded case's replay lacks, without replacing any it holds.

Usage: python3 scripts/fill_replays.py BINARY CASE.yaml...

For a case recorded from public sources, each `run` step runs live with --record into an empty
folder, with a fresh cache, and every reply file the case's replay folder lacks is kept. For a
synthetic case, nothing is recorded: each step replays its folder with --observe and the requests
no reply answers are printed, for a person to write. Kept files go to stdout as one base64
tar.gz between BEGIN and END lines, paths relative to tests/replies, so the branch that asked
can unpack them: base64 -d | tar xz -C tests/replies. Only public, keyless sources are reached.
"""
import base64
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
REPLIES = ROOT / 'tests' / 'replies'
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')


def environment(home):
    env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
    env['HOME'] = str(home)
    env['XDG_CACHE_HOME'] = str(home / 'cache')
    env['XDG_CONFIG_HOME'] = str(home / 'config')
    return env


# Replies these sources' terms keep out of the repository are never kept.
UNKEPT = ('semantic-scholar', 'clinpgx')


def load(path):
    text = Path(path).read_text()
    try:
        return json.loads(text)
    except ValueError:
        import yaml
        return yaml.safe_load(text)


def live(case):
    check = str(case.get('live_check') or '').lower()
    return 'synthetic' not in check or 'recorded live' in check


def record(binary, replay, steps, work, kept):
    for at, args in enumerate(steps):
        folder = work / f'record-{at}'
        home = work / f'home-{at}'
        home.mkdir()
        done = subprocess.run([binary, '--record', str(folder), *args], capture_output=True,
                              env=environment(home), timeout=600)
        print(f'## step {at} exit={done.returncode} {" ".join(args)}', flush=True)
        for path in sorted(folder.rglob('*.json')) if folder.is_dir() else ():
            relative = path.relative_to(folder)
            target = replay / relative
            if target.exists() or (str(replay), relative) in kept or relative.parts[0] in UNKEPT:
                continue
            kept[(str(replay), relative)] = (replay.relative_to(REPLIES) / relative, path)
            url = json.loads(path.read_text()).get('url', '')
            print(f'   kept {relative.parts[0]} {url[:300]}', flush=True)


def observe(binary, replay, steps, work):
    copy = work / 'replay'
    shutil.copytree(replay, copy)
    for at, args in enumerate(steps):
        home = work / f'home-{at}'
        home.mkdir()
        log = work / f'observe-{at}.jsonl'
        done = subprocess.run([binary, '--replay', str(copy), '--observe', str(log), *args],
                              capture_output=True, env=environment(home), timeout=600)
        print(f'## step {at} exit={done.returncode} {" ".join(args)}', flush=True)
        for line in log.read_text().splitlines() if log.exists() else ():
            item = json.loads(line)
            if item.get('status') is None and not item.get('cached'):
                print(f'   miss {item.get("source")} {item.get("url")}', flush=True)


def main():
    binary, *cases = sys.argv[1:]
    kept = {}
    with tempfile.TemporaryDirectory() as scratch:
        for number, name in enumerate(cases):
            case = load(name)
            replay = REPLIES / case['replay']
            steps = [[str(arg) for arg in step['run']] for step in case.get('steps', []) if step.get('run')]
            work = Path(scratch) / str(number)
            work.mkdir()
            print(f'# {name} {"live" if live(case) else "synthetic"} {case["replay"]}', flush=True)
            if live(case):
                record(binary, replay, steps, work, kept)
            else:
                observe(binary, replay, steps, work)
        archive = io.BytesIO()
        with tarfile.open(fileobj=archive, mode='w:gz') as tar:
            for relative, path in kept.values():
                tar.add(path, arcname=str(relative))
        print('BEGIN replies')
        print(base64.b64encode(archive.getvalue()).decode())
        print('END replies')


if __name__ == '__main__':
    main()
