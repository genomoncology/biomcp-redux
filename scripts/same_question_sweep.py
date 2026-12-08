"""Ask each question of a sweep file several ways against live sources and print every reply.

Usage: python3 scripts/same_question_sweep.py [--record] [--pause SECONDS] SWEEP.json [GROUP_PREFIX...]

SWEEP.json maps a group name to a list of ways to ask the same question: an argument list
for the CLI, or {"mcp": {"name": TOOL, "arguments": {...}}} for one typed MCP call. Each reply
prints as one line, `SQ <json>`, with the group, the way's index, the arguments, the exit code
and the parsed reply, so the log can be compared offline. Only public, keyless sources are
reached: no key enters the product's environment. With --record, each CLI way also records its
source replies, and the folder of each group, the union of its ways' replies, prints at the end
as a base64 tar between BEGIN-FIXTURE and END-FIXTURE lines, so the log hands back fixtures.
With --pause, groups run one at a time with SECONDS between ways, for keyless sources such as
NCBI that count requests per address across processes.
"""
import base64
import concurrent.futures
import io
import shutil
import tarfile
import json
import os
import subprocess
import sys
import tempfile
import time

BUILD = ('cargo', 'build', '--locked', '-p', 'biomcp', '--bin', 'biomcp')
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')
RAW_LIMIT = 60000
WORKERS = 4
PAUSE = 0.0


def mcp_input(call):
    messages = (
        {'jsonrpc': '2.0', 'id': 1, 'method': 'initialize',
         'params': {'protocolVersion': '2025-06-18', 'capabilities': {},
                    'clientInfo': {'name': 'sweep', 'version': '0'}}},
        {'jsonrpc': '2.0', 'method': 'notifications/initialized'},
        {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': call},
    )
    return ''.join(json.dumps(message) + '\n' for message in messages)


def mcp_reply(out):
    for line in out.splitlines():
        try:
            message = json.loads(line)
        except ValueError:
            continue
        if message.get('id') != 2:
            continue
        result = message.get('result') or {}
        if 'structuredContent' in result:
            return json.dumps(result['structuredContent'])
        texts = [part.get('text', '') for part in result.get('content', [])]
        return texts[-1] if texts else json.dumps(message)
    return out


def run_group(binary, home, name, ways, record=None):
    lines = []
    for index, args in enumerate(ways):
        if PAUSE:
            time.sleep(PAUSE)
        env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
        env['HOME'] = os.path.join(home, name) if record else home
        os.makedirs(env['HOME'], exist_ok=True)
        if isinstance(args, dict):
            command, given = [binary, 'serve', '--tool-mode', 'typed'], mcp_input(args['mcp'])
        elif record:
            folder = os.path.join(record, name, str(index))
            os.makedirs(folder)
            command, given = [binary, '--record', folder, *args], None
        else:
            command, given = [binary, *args], None
        # Each command keeps its own source deadlines; the pm job bounds the whole sweep.
        done = subprocess.run(command, env=env, capture_output=True, text=True, input=given)
        code, out = done.returncode, done.stdout
        if given is not None:
            out = mcp_reply(out)
        try:
            reply = json.loads(out)
        except ValueError:
            reply = out[:RAW_LIMIT]
        lines.append('SQ ' + json.dumps({'g': name, 'i': index, 'args': args, 'exit': code,
                                         'reply': reply}, separators=(',', ':')))
    return lines


def trim_hgnc(path, words):
    """Keep the HGNC set's header and the rows a group's words name, as the case fixtures do."""
    reply = json.load(open(path))
    if 'hgnc_complete_set' not in reply['url']:
        return
    for exchange in reply['exchanges']:
        lines = exchange['body']['value'].split('\n')
        header = lines[0].split('\t')
        columns = [header.index(name) for name in ('symbol', 'alias_symbol', 'prev_symbol')]
        kept = [lines[0]]
        for line in lines[1:]:
            cells = line.split('\t')
            names = {name.strip('"').lower() for column in columns if column < len(cells)
                     for name in cells[column].split('|')}
            if names & words:
                kept.append(line)
        exchange['body']['value'] = '\n'.join(kept) + '\n'
    json.dump(reply, open(path, 'w'), indent=2)


def merged(record, sweep):
    """One folder per group holding every way's recorded replies."""
    out = os.path.join(record, 'merged')
    for group in os.listdir(record):
        if group == 'merged':
            continue
        for way in os.listdir(os.path.join(record, group)):
            shutil.copytree(os.path.join(record, group, way), os.path.join(out, group),
                            dirs_exist_ok=True)
        words = {word.lower() for way in sweep[group] if isinstance(way, list)
                 for arg in way for word in arg.replace(',', ' ').split()}
        hgnc = os.path.join(out, group, 'hgnc')
        for reply in os.listdir(hgnc) if os.path.isdir(hgnc) else ():
            trim_hgnc(os.path.join(hgnc, reply), words)
    return out


def main():
    arguments = sys.argv[1:]
    record = arguments[0] == '--record'
    if record:
        arguments = arguments[1:]
    global PAUSE
    if arguments[0] == '--pause':
        PAUSE, arguments = float(arguments[1]), arguments[2:]
    sweep = json.load(open(arguments[0]))
    prefixes = arguments[1:]
    subprocess.run(BUILD, check=True)
    binary = os.path.join(os.environ.get('CARGO_TARGET_DIR', 'target'), 'debug', 'biomcp')
    binary = os.path.abspath(binary)
    with tempfile.TemporaryDirectory() as home, tempfile.TemporaryDirectory() as folder:
        groups = [(name, ways) for name, ways in sweep.items()
                  if not prefixes or any(name.startswith(prefix) for prefix in prefixes)]
        target = folder if record else None
        with concurrent.futures.ThreadPoolExecutor(1 if PAUSE else WORKERS) as pool:
            for lines in pool.map(lambda group: run_group(binary, home, *group, target), groups):
                for line in lines:
                    print(line, flush=True)
        if record and os.listdir(folder):
            data = io.BytesIO()
            with tarfile.open(fileobj=data, mode='w:gz') as tar:
                tar.add(merged(folder, sweep), arcname='.')
            print('BEGIN-FIXTURE')
            print(base64.b64encode(data.getvalue()).decode())
            print('END-FIXTURE')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
