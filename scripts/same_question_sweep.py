"""Ask each question of a sweep file several ways against live sources and print every reply.

Usage: python3 scripts/same_question_sweep.py SWEEP.json [GROUP_PREFIX...]

SWEEP.json maps a group name to a list of ways to ask the same question: an argument list
for the CLI, or {"mcp": {"name": TOOL, "arguments": {...}}} for one typed MCP call. Each reply
prints as one line, `SQ <json>`, with the group, the way's index, the arguments, the exit code
and the parsed reply, so the log can be compared offline. Only public, keyless sources are
reached: no key enters the product's environment.
"""
import concurrent.futures
import json
import os
import subprocess
import sys
import tempfile

BUILD = ('cargo', 'build', '--locked', '-p', 'biomcp', '--bin', 'biomcp')
PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')
RAW_LIMIT = 60000
WORKERS = 4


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


def run_group(binary, home, name, ways):
    lines = []
    for index, args in enumerate(ways):
        env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
        env['HOME'] = home
        if isinstance(args, dict):
            command, given = [binary, 'serve', '--tool-mode', 'typed'], mcp_input(args['mcp'])
        else:
            command, given = [binary, *args], None
        try:
            done = subprocess.run(command, env=env, capture_output=True, text=True,
                                  timeout=300, input=given)
            code, out = done.returncode, done.stdout
            if given is not None:
                out = mcp_reply(out)
        except subprocess.TimeoutExpired:
            code, out = 'timeout', ''
        try:
            reply = json.loads(out)
        except ValueError:
            reply = out[:RAW_LIMIT]
        lines.append('SQ ' + json.dumps({'g': name, 'i': index, 'args': args, 'exit': code,
                                         'reply': reply}, separators=(',', ':')))
    return lines


def main():
    sweep = json.load(open(sys.argv[1]))
    prefixes = sys.argv[2:]
    subprocess.run(BUILD, check=True)
    binary = os.path.join(os.environ.get('CARGO_TARGET_DIR', 'target'), 'debug', 'biomcp')
    binary = os.path.abspath(binary)
    with tempfile.TemporaryDirectory() as home:
        groups = [(name, ways) for name, ways in sweep.items()
                  if not prefixes or any(name.startswith(prefix) for prefix in prefixes)]
        with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
            for lines in pool.map(lambda group: run_group(binary, home, *group), groups):
                for line in lines:
                    print(line, flush=True)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
