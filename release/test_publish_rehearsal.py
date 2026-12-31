"""Rehearse the release's one publication job with local stand-ins for the five channels.

The steps come from release.yml itself and run in order in a fresh folder, as on a new runner.
GitHub, the container registry, PyPI, the Homebrew tap and the MCP Registry are files here;
any other address ends the rehearsal.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

from release.test_publication import DOCKER
from release.test_wait import machine_wait
from release.test_workflow_contracts import RELEASE, ROOT, jobs
from release.workflow import PLATFORMS

VERSION, REVISION = '1.1.0', 'a' * 40
IMAGE = 'ghcr.io/genomoncology/biomcp:' + VERSION
CLI = sorted(f"biomcp_cli-{VERSION}-py3-none-{row['platform']}.whl" for row in PLATFORMS)
PYTHON = f'biomcp_python-{VERSION}-py3-none-any.whl'
WRITES = [('GitHub', ['github v' + VERSION]),
          ('container', ['ghcr ' + IMAGE + '-amd64', 'ghcr ' + IMAGE + '-arm64', 'ghcr ' + IMAGE]),
          ('PyPI', ['pypi ' + name for name in [*CLI, PYTHON]]),
          ('Homebrew', ['homebrew']),
          ('MCP Registry', ['registry ' + VERSION])]
ALL = [write for _, writes in WRITES for write in writes]

# Python loads sitecustomize at its start, so every step reads these pages and no real address.
NETWORK = r'''import io, json, os, time, urllib.error, urllib.request
skipped, monotonic = [0], time.monotonic
time.sleep = lambda seconds: skipped.append(seconds)
time.monotonic = lambda: monotonic() + sum(skipped)
def urlopen(request, timeout=None):
    url = getattr(request, 'full_url', request)
    world = json.load(open(os.environ['WORLD']))
    if url.startswith('https://pypi.org/simple/'):
        place, page = 'PyPI', {'files': [{'filename': name, 'hashes': {'sha256': digest}}
                                         for name, digest in world['pypi'][url.split('/')[4]].items()]}
    elif url == ('https://registry.modelcontextprotocol.io/v0.1/servers/'
                 'io.github.genomoncology%2Fbiomcp/versions'):
        place, page = 'MCP Registry', {'servers': [{'server': record} for record in world['registry']], 'metadata': {}}
    else:
        raise SystemExit('a rehearsal reaches no real address: ' + url)
    if world['unreadable'] == place:
        raise urllib.error.HTTPError(url, 404, 'Not Found', {}, None)
    return io.BytesIO(json.dumps(page).encode())
urllib.request.urlopen = urlopen
'''

TOOL = r'''import hashlib, json, os, sys
from pathlib import Path
path = Path(os.environ['WORLD'])
world, args = json.loads(path.read_text()), sys.argv[1:]
name = Path(sys.argv[0]).name
if name == 'gh' and args[0] == 'api':
    if world['unreadable'] == 'GitHub':
        sys.exit('gh: Not Found (HTTP 404)')
    print(json.dumps([world['releases']]))
elif name == 'gh' and args[:2] == ['release', 'create']:
    option = lambda key: args[args.index(key) + 1]
    world['releases'].append({
        'tag_name': args[2], 'draft': False, 'prerelease': False, 'name': option('--title'),
        'body': Path(option('--notes-file')).read_text(),
        'assets': [{'name': Path(asset).name, 'digest': 'sha256:' + hashlib.sha256(Path(asset).read_bytes()).hexdigest()}
                   for asset in args[args.index('--latest=false') + 1:]]})
    write = 'github ' + args[2]
elif name == 'mcp-publisher' and args == ['publish']:
    world['registry'].append(json.loads(Path('server.json').read_text()))
    write = 'registry ' + world['registry'][-1]['version']
elif [name, *args] != ['mcp-publisher', 'login', 'github-oidc']:
    sys.exit('no stand-in for ' + ' '.join([name, *args]))
if 'write' in globals():
    path.write_text(json.dumps(world))
    with open(os.environ['WRITES'], 'a') as log:
        log.write(write + '\n')
'''


class Stopped(Exception):
    pass


class World:
    """The five channels as files, with an older version in each, and the staged candidate."""

    def __init__(self, root):
        self.root, self.runs, self.attested = root, 0, []
        self.world, self.docker, self.log = root / 'world.json', root / 'docker.json', root / 'writes'
        self.log.touch()
        staged = self.staged = root / 'candidate'
        staged.mkdir()
        for name in [*CLI, PYTHON, 'install.sh', 'biomcp-container-amd64.tar', 'biomcp-container-arm64.tar']:
            (staged / name).write_text('contents of ' + name)
        (staged / 'candidate.json').write_text(json.dumps({'version': VERSION, 'revision': REVISION}))
        (staged / 'RELEASE-NOTES.md').write_text('Notes\n')
        (staged / 'biomcp.rb').write_text('class Biomcp < Formula\n  version "' + VERSION + '"\nend\n')
        (staged / 'server.json').write_text(json.dumps({'version': VERSION}))
        old = {'biomcp-cli': {'biomcp_cli-1.0.9-py3-none-win_amd64.whl': '0' * 64},
               'biomcp-python': {'biomcp_python-1.0.9-py3-none-any.whl': '0' * 64}}
        self.world.write_text(json.dumps({
            'unreadable': None, 'pypi': old, 'registry': [{'version': '1.0.9'}],
            'releases': [{'tag_name': 'v1.0.9', 'draft': False, 'prerelease': False, 'name': 'BioMCP 1.0.9',
                          'body': '', 'assets': []}]}))
        self.docker.write_text(json.dumps({'registry': {}, 'tags': {}, 'calls': [], 'local': {
            'amd64': 'sha256:' + '1' * 64, 'arm64': 'sha256:' + '2' * 64}}))
        tools = root / 'tools'
        tools.mkdir()
        for name, program in [('gh', TOOL), ('mcp-publisher', TOOL), ('docker', DOCKER)]:
            (tools / name).write_text('#!' + sys.executable + '\n' + program)
            (tools / name).chmod(0o700)
        (tools / 'python3').write_text('#!/bin/sh\nexec "' + sys.executable + '" "$@"\n')
        (tools / 'python3').chmod(0o700)
        (root / 'network').mkdir()
        (root / 'network/sitecustomize.py').write_text(NETWORK)
        self.env = {'PATH': str(tools) + os.pathsep + os.defpath, 'PYTHONPATH': str(root / 'network'),
                    'HOME': str(root), 'GIT_CONFIG_NOSYSTEM': '1', 'WORLD': str(self.world),
                    'DOCKER_STATE': str(self.docker), 'WRITES': str(self.log),
                    'GITHUB_REPOSITORY': 'genomoncology/biomcp', 'GITHUB_REF': 'refs/tags/v' + VERSION,
                    'GITHUB_SHA': REVISION}
        self.tap = root / 'tap.git'
        self.git('init', '--quiet', '--bare', '--initial-branch=main', str(self.tap))
        self.formula('class Biomcp < Formula\n  version "1.0.9"\nend\n')
        hook = self.tap / 'hooks/post-receive'
        hook.parent.mkdir(exist_ok=True)
        hook.write_text('#!/bin/sh\necho homebrew >> "$WRITES"\n')
        hook.chmod(0o700)

    def git(self, *args):
        subprocess.run(['git', *args], env=self.env, check=True, capture_output=True, timeout=machine_wait(30))

    def formula(self, text):
        """Put a formula into the tap as another person would."""
        with tempfile.TemporaryDirectory(dir=self.root) as directory:
            self.git('clone', '--quiet', str(self.tap), directory)
            path = Path(directory) / 'Formula/biomcp.rb'
            path.parent.mkdir(exist_ok=True)
            path.write_text(text)
            self.git('-C', directory, 'add', '.')
            self.git('-C', directory, '-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid',
                     'commit', '--quiet', '-m', 'Change the formula')
            self.git('-C', directory, 'push', '--quiet', 'origin', 'HEAD:main')

    def change(self, path, **values):
        path.write_text(json.dumps({**json.loads(path.read_text()), **values}))

    def writes(self):
        return self.log.read_text().splitlines()

    def upload(self, folder, limit):
        """PyPI takes each file name once and for all."""
        world = json.loads(self.world.read_text())
        files = sorted(folder.iterdir())
        if not files:
            raise AssertionError('the upload action refuses an empty folder')
        for path in files[:limit]:
            project = world['pypi']['biomcp-cli' if path.name in CLI else 'biomcp-python']
            if path.name in project:
                raise AssertionError('uploaded twice: ' + path.name)
            project[path.name] = hashlib.sha256(path.read_bytes()).hexdigest()
            self.world.write_text(json.dumps(world))
            with self.log.open('a') as log:
                log.write('pypi ' + path.name + '\n')
        if limit is not None:
            raise Stopped('the upload lost its connection')

    def run(self, event='push', stop_after=None, wheels=None):
        """Run the job on a fresh runner. stop_after ends it after the step with that text;
        wheels ends it after so many uploads."""
        self.runs += 1
        runner = self.root / ('runner-' + str(self.runs))
        runner.mkdir()
        temp = self.root / ('temp-' + str(self.runs))
        temp.mkdir()
        output, outputs = temp / 'output', {}
        values = {'github.event_name': event, 'github.repository': 'genomoncology/biomcp',
                  'github.event.repository.private': False, 'inputs.rehearsal': event != 'push'}
        for step in jobs(RELEASE.read_text())['publish'].split('\n      - ')[1:]:
            field = {key: value for key, value in re.findall(r'(?m)^ *([\w-]+): (.*)$', step)}
            condition = re.sub(r'steps\.([\w-]+)\.outputs\.([\w-]+)',
                               lambda name: repr(outputs.get(name[1], {}).get(name[2])), field.get('if', 'True'))
            for name, value in values.items():
                condition = condition.replace(name, repr(value))
            if not eval(condition.replace('&&', 'and').replace('||', 'or').replace('true', 'True')  # noqa: S307
                        .replace("'True'", "'true'")):
                continue
            action = field.get('uses', '').split('@')[0]
            if action == 'actions/checkout' and 'repository' not in field:
                (runner / 'release').symlink_to(ROOT / 'release')
            elif action == 'actions/checkout':
                self.git('clone', '--quiet', str(self.tap), str(runner / field['path']))
            elif action == 'actions/download-artifact':
                shutil.copytree(self.staged, runner / field['path'])
            elif action == 'pypa/gh-action-pypi-publish':
                self.upload(runner / field['packages-dir'], wheels)
            elif action == 'actions/attest':
                self.attested.append(outputs['image']['digest'] if field['push-to-registry'] == 'true' else 'staged')
            elif action in ('sigstore/cosign-installer', 'docker/login-action'):
                pass
            elif action:
                raise AssertionError('no stand-in for ' + action)
            elif 'install-mcp-publisher' not in step:  # The stand-in is installed already.
                output.write_text('')
                script = field['run'] if field['run'] != '|' else step.split('run: |\n')[1]
                result = subprocess.run(['bash', '-e', '-o', 'pipefail', '-c', script], cwd=runner, text=True,
                                        env={**self.env, 'GITHUB_EVENT_NAME': event, 'RUNNER_TEMP': str(temp),
                                             'GITHUB_OUTPUT': str(output), 'SIGNED': 'true',
                                             'GITHUB_STEP_SUMMARY': str(temp / 'summary')},
                                        capture_output=True, timeout=machine_wait(60))
                if result.returncode:
                    raise Stopped(result.stderr)
                outputs[field.get('id')] = dict(line.split('=', 1) for line in output.read_text().splitlines())
            if stop_after and stop_after in step:
                raise Stopped('stopped after ' + stop_after)


class PublishRehearsal(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def new_world(self, name):
        root = self.root / name.replace(' ', '-')
        root.mkdir()
        return World(root)

    def test_a_dispatch_reaches_the_job_and_no_channel(self):
        world = self.new_world('dispatch')
        world.run(event='workflow_dispatch')
        self.assertEqual((world.writes(), world.attested), ([], ['staged']))

    def test_a_job_that_stops_anywhere_goes_on_without_publishing_twice(self):
        for name, stop, written in [
                ('before any channel', {'stop_after': 'install-mcp-publisher'}, 0),
                ('after GitHub', {'stop_after': 'publication.py github'}, 1),
                ('after the second channel', {'stop_after': 'publication.py ghcr'}, 4),
                ('within the PyPI upload', {'wheels': 2}, 6),
                ('between the PyPI packages', {'stop_after': 'packages-dir: pypi/'}, 9),
                ('after PyPI', {'stop_after': 'packages-dir: pypi-python/'}, 10),
                ('after Homebrew', {'stop_after': 'publication.py homebrew'}, 11),
                ('after everything', {'stop_after': 'publication.py registry'}, 12)]:
            with self.subTest(name):
                world = self.new_world(name)
                with self.assertRaises(Stopped):
                    world.run(**stop)
                self.assertEqual(world.writes(), ALL[:written])
                world.run()
                self.assertEqual(world.writes(), ALL)
                self.assertEqual(world.attested[-1], json.loads(world.docker.read_text())['registry'][IMAGE]['digest'])

    def test_a_container_push_that_stops_between_its_images_goes_on(self):
        world = self.new_world('images')
        world.change(world.docker, pushes_left=1)
        with self.assertRaisesRegex(Stopped, 'docker'):
            world.run()
        self.assertEqual(world.writes(), ALL[:2])
        world.change(world.docker, pushes_left=-1)
        world.run()
        self.assertEqual(world.writes(), ALL)

    def test_a_channel_that_cannot_be_read_stops_the_job_before_it_writes_there(self):
        written = 0
        for place, writes in WRITES:
            with self.subTest(place):
                world = self.new_world(place)
                world.change(world.world, unreadable=place)
                message = '404'
                if place == 'container':
                    world.change(world.docker, unreadable=True)
                    message = 'cannot read .* denied'
                if place == 'Homebrew':
                    world.formula('no version here\n')
                    message = 'cannot read the version'
                with self.assertRaisesRegex(Stopped, message):
                    world.run()
                before = [] if place != 'Homebrew' else ['homebrew']  # The stand-in person's own change.
                self.assertEqual(world.writes(), before + ALL[:written])
            written += len(writes)

    def test_other_content_under_the_same_version_stops_the_job(self):
        def github(world):
            releases = json.loads(world.world.read_text())['releases']
            releases[-1]['assets'][0]['digest'] = 'sha256:' + 'f' * 64
            world.change(world.world, releases=releases)

        def draft(world):
            releases = json.loads(world.world.read_text())['releases']
            releases[-1]['draft'] = True
            world.change(world.world, releases=releases)

        def container(world):
            world.change(world.docker, local={'amd64': 'sha256:' + '1' * 64, 'arm64': 'sha256:' + '3' * 64})

        def pypi(world):
            files = json.loads(world.world.read_text())['pypi']
            files['biomcp-python'][PYTHON] = 'f' * 64
            world.change(world.world, pypi=files)

        def homebrew(world):
            world.formula('class Biomcp < Formula\n  version "' + VERSION + '"\n  revision 1\nend\n')

        def registry(world):
            world.change(world.world, registry=[{'version': VERSION, 'title': 'Another'}])

        for change, message in [(github, 'other content'), (draft, 'draft or prerelease'),
                                (container, 'different images'), (pypi, 'other content'),
                                (homebrew, 'other content'), (registry, 'another record')]:
            with self.subTest(change.__name__):
                world = self.new_world(change.__name__)
                world.run()
                change(world)
                before = world.writes()
                with self.assertRaisesRegex(Stopped, message):
                    world.run()
                self.assertEqual(world.writes(), before)

    def test_a_newer_formula_stays(self):
        world = self.new_world('newer')
        world.formula('class Biomcp < Formula\n  version "1.10.0"\nend\n')
        world.run()
        self.assertEqual(world.writes(), ['homebrew'] + [write for write in ALL if write != 'homebrew'])


if __name__ == '__main__':
    unittest.main()
