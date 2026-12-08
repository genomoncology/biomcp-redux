"""Run biomcp commands live and print what each reply settled, one line each, for name probes.

Usage: python3 scripts/name_probe.py BINARY COMMAND...

Each COMMAND is a JSON argument list, such as '["get","drug","Plavix"]'. One `NP <json>` line
per command gives its status, wall seconds, record ID and name, page total, every drug-name
notice's names and message, and the reply's problems. Only public, keyless sources are reached.
"""
import json
import os
import subprocess
import sys
import tempfile
import time

PASSED_ENVIRONMENT = ('PATH', 'LANG', 'http_proxy', 'HTTP_PROXY', 'https_proxy', 'HTTPS_PROXY',
                      'no_proxy', 'NO_PROXY')


def summary(reply):
    result = reply.get('result') or {}
    header = result.get('header') or {}
    notices = [notice for source in reply.get('sources', [])
               for notice in source.get('notices', []) if 'names' in notice]
    return {
        'status': reply.get('status'),
        'id': header.get('id'),
        'name': header.get('name'),
        'resolution': header.get('name_resolution'),
        'total': (reply.get('page') or {}).get('total'),
        'names': [{'names': notice.get('names'), 'message': notice.get('message')}
                  for notice in notices],
        'incomplete': reply.get('incomplete'),
        'problems': [problem.get('message') or problem for problem in reply.get('problems', [])],
        'sources': [(source.get('source'), source.get('state'), source.get('reason'))
                    for source in reply.get('sources', [])],
    }


def main():
    binary, *commands = sys.argv[1:]
    with tempfile.TemporaryDirectory() as home:
        env = {key: os.environ[key] for key in PASSED_ENVIRONMENT if key in os.environ}
        env['HOME'] = home
        for command in commands:
            args = json.loads(command)
            started = time.monotonic()
            done = subprocess.run([binary, *args], env=env, capture_output=True, text=True)
            seconds = round(time.monotonic() - started, 2)
            try:
                line = summary(json.loads(done.stdout))
            except ValueError:
                line = {'stdout': done.stdout[:400], 'stderr': done.stderr[:400]}
            print('NP ' + json.dumps({'run': args, 'exit': done.returncode, 'seconds': seconds,
                                      **line}, separators=(',', ':')), flush=True)


if __name__ == '__main__':
    main()
