"""Publication contracts keep channel credentials behind production tag guards and check installs."""
import json
import hashlib
import io
import os
import re
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from release.test_wait import machine_wait

# A fake docker keeps a registry in a state file: pushes add tags, and imagetools reads them.
DOCKER = r'''import hashlib, json, os, sys
path = os.environ['DOCKER_STATE']
state = json.load(open(path))
args = sys.argv[1:]
state['calls'].append(args)
def digest(text):
    return 'sha256:' + hashlib.sha256(text.encode()).hexdigest()
def save():
    json.dump(state, open(path, 'w'))
def wrote(reference):
    if 'WRITES' in os.environ:
        with open(os.environ['WRITES'], 'a') as log:
            log.write('ghcr ' + reference + '\n')
registry = state['registry']
if args[:2] == ['image', 'inspect']:
    print(state['local'][args[-1].split(':')[1]])
elif args[0] == 'tag':
    state['tags'][args[2]] = state['local'][args[1].split(':')[1]]
elif args[0] == 'push':
    if state.get('pushes_left') == 0:
        sys.exit('ERROR: connection reset')
    state['pushes_left'] = state.get('pushes_left', -1) - 1
    config = state['tags'][args[1]]
    entry = {'digest': digest('manifest ' + config), 'raw': {'config': {'digest': config}}}
    wrote(args[1])
    registry[args[1]] = registry[args[1].rsplit(':', 1)[0] + '@' + entry['digest']] = entry
elif args[:2] == ['manifest', 'create']:
    state['index'] = args[3:]
elif args[:2] == ['manifest', 'push']:
    manifests = [{'digest': registry[name]['digest'], 'platform': {'architecture': name.rsplit('-', 1)[1]}}
                 for name in state['index']]
    registry[args[2]] = {'digest': digest(json.dumps(manifests)), 'raw': {'manifests': manifests}}
    wrote(args[2])
    print(registry[args[2]]['digest'])
elif args[:3] == ['buildx', 'imagetools', 'inspect']:
    entry = registry.get(args[3])
    if state.get('unreadable'):
        save()
        sys.exit('ERROR: credential helper not found: denied')
    if entry is None:
        save()
        sys.exit('ERROR: ' + args[3] + ': not found')
    print(json.dumps({'digest': entry['digest']} if '--format' in args else entry['raw']))
save()
'''


class Publication(unittest.TestCase):
    def test_one_job_publishes_every_channel_in_order_and_dispatch_cannot_publish(self):
        workflow = Path('.github/workflows/release.yml').read_text()
        job = workflow.split('\n  publish:\n', 1)[1].split('\n  post-publish:\n')[0]
        self.assertIn('needs: [candidate, stage, staged-homebrew, staged-payload]', job)
        self.assertIn("github.event_name == 'push' && github.repository == 'genomoncology/biomcp') || inputs.rehearsal", job)
        self.assertEqual(job.count('attestations: true'), 2)
        order = ['publication.py github', 'publication.py ghcr', 'push-to-registry: true', 'publication.py wheels',
                 'packages-dir: pypi/', 'packages-dir: pypi-python/', 'publication.py homebrew', 'publication.py registry']
        self.assertEqual([job.count(step) for step in order], [1] * len(order))
        self.assertEqual(sorted(order, key=job.index), order)
        latest = workflow.split('\n  publish-latest:\n', 1)[1]
        for part in (job, latest):
            self.assertIn('if: inputs.rehearsal', part)
            for step in part.split('      - name: ')[1:]:
                if not step.startswith(('Report the rehearsal boundary', 'Enumerate every staged artifact',
                                        'Attest every staged artifact')):
                    self.assertIn("if: github.event_name == 'push' && github.repository == 'genomoncology/biomcp'", step)
        self.assertIn('attestations: true', workflow)
        self.assertIn('subject-digest: ${{ steps.image.outputs.digest }}', workflow)
        self.assertIn('push-to-registry: true', workflow)
        self.assertIn('make fmt lint test docs-check', workflow)
        post = workflow.split('\n  post-publish:\n')[1]
        self.assertIn("if: (github.event_name == 'push' && github.repository == 'genomoncology/biomcp') || inputs.rehearsal", post)
        self.assertIn("if: github.event_name == 'push' && github.repository == 'genomoncology/biomcp'", post)
        self.assertIn('if: inputs.rehearsal', post)
        for channel in ['pypi', 'biomcp-python', 'ghcr', 'homebrew', 'installer', 'registry']:
            self.assertIn('channel: ' + channel, post)
        # biomcp.org serves the installer; the release checks it but never commits it.
        self.assertNotIn('publish-installer', workflow)
        self.assertNotIn('gh-pages', workflow)
        self.assertIn('needs: [candidate, publish]', post)

    def test_published_registry_record_names_the_package_and_the_hosted_service(self):
        from release.published import registry
        record = json.loads(Path('server.json').read_text())
        record['version'] = record['packages'][0]['version'] = '1.0.1'
        without_remote = {key: value for key, value in record.items() if key != 'remotes'}
        with patch('release.published.pypi', return_value=['biomcp']) as install, \
                patch('release.published.fetch') as fetched:
            fetched.return_value = json.dumps({'server': without_remote})
            with self.assertRaisesRegex(ValueError, 'hosted service differs'):
                registry(Path('.'), '1.0.1')
            install.assert_not_called()
            fetched.return_value = json.dumps({'server': record})
            self.assertEqual(registry(Path('.'), '1.0.1'), ['biomcp'])

    def test_pypi_selection_requires_both_versions_and_separates_uploads(self):
        from contextlib import chdir, redirect_stderr, redirect_stdout
        from release.publication import wheels
        from release.workflow import PLATFORMS
        with tempfile.TemporaryDirectory() as directory, chdir(directory):
            staged = Path('staged')
            staged.mkdir()
            native = {f"biomcp_cli-1.0.0-py3-none-{row['platform']}.whl" for row in PLATFORMS}
            for name in native:
                (staged / name).touch()
            old = staged / 'biomcp_python-0.7.3-py3-none-any.whl'
            old.touch()
            with self.assertRaisesRegex(ValueError, 'matching biomcp-python'):
                wheels(staged, '1.0.0')
            package = old.rename(staged / 'biomcp_python-1.0.0-py3-none-any.whl')
            with patch('release.publication.on_pypi', return_value={}), \
                    redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                wheels(staged, '1.0.0')
            self.assertEqual({p.name for p in Path('pypi').iterdir()}, native)
            self.assertEqual([p.name for p in Path('pypi-python').iterdir()], [package.name])

    def test_publication_command_refuses_unapproved_repository_event_or_source(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'candidate.json').write_text(json.dumps({'version': '1.0.0', 'revision': 'a' * 40}))
            base = {**os.environ, 'GITHUB_REPOSITORY': 'genomoncology/biomcp',
                    'GITHUB_EVENT_NAME': 'push', 'GITHUB_REF': 'refs/tags/v1.0.0', 'GITHUB_SHA': 'a' * 40}
            for name, value in [('GITHUB_REPOSITORY', 'example/scratch'), ('GITHUB_EVENT_NAME', 'workflow_dispatch'),
                                ('GITHUB_REF', 'refs/heads/main'), ('GITHUB_SHA', 'b' * 40)]:
                result = subprocess.run([sys.executable, 'release/publication.py', 'wheels', '--staged', str(root)],
                                        env={**base, name: value}, capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('publication identity', result.stderr)

    def test_container_publication_never_re_points_a_published_version(self):
        image = 'ghcr.io/genomoncology/biomcp:1.0.0'
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            staged = root / 'staged'
            staged.mkdir()
            (staged / 'candidate.json').write_text(json.dumps({'version': '1.0.0', 'revision': 'a' * 40}))
            tools = root / 'tools'
            tools.mkdir()
            (tools / 'docker').write_text('#!' + sys.executable + '\n' + DOCKER)
            (tools / 'docker').chmod(0o700)
            state = root / 'state.json'
            env = {**os.environ, 'PATH': str(tools) + os.pathsep + os.defpath, 'DOCKER_STATE': str(state),
                   'GITHUB_REPOSITORY': 'genomoncology/biomcp', 'GITHUB_EVENT_NAME': 'push',
                   'GITHUB_REF': 'refs/tags/v1.0.0', 'GITHUB_SHA': 'a' * 40}
            first = {'amd64': 'sha256:' + '1' * 64, 'arm64': 'sha256:' + '2' * 64}

            def publish(local, registry, unreadable=False):
                state.write_text(json.dumps({'local': local, 'registry': registry, 'tags': {},
                                             'calls': [], 'unreadable': unreadable}))
                result = subprocess.run([sys.executable, 'release/publication.py', 'ghcr', '--staged', str(staged)],
                                        env=env, capture_output=True, text=True, timeout=machine_wait(30))
                after = json.loads(state.read_text())
                pushes = [call for call in after['calls'] if call[0] == 'push' or call[:2] == ['manifest', 'push']]
                return result, after['registry'], pushes

            result, published, pushes = publish(first, {})
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(len(pushes), 3)
            digest = published[image]['digest']
            self.assertEqual(result.stdout, 'digest=' + digest + '\n')

            # A rerun of the same staged images reuses the published digest and pushes nothing.
            result, after, pushes = publish(first, published)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual((result.stdout, pushes, after), ('digest=' + digest + '\n', [], published))

            changed = {**first, 'arm64': 'sha256:' + '3' * 64}
            for name, registry, unreadable in [
                    ('different images under the version', published, False),
                    ('different image under one architecture tag',
                     {key: value for key, value in published.items() if key != image}, False),
                    # The absent amd64 tag must not be pushed before the arm64 refusal.
                    ('different image under a later architecture tag',
                     {key: value for key, value in published.items() if key not in (image, image + '-amd64')},
                     False),
                    ('registry unreadable', published, True)]:
                with self.subTest(name):
                    result, after, pushes = publish(changed, registry, unreadable)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertIn('denied' if unreadable else 'never re-points a version tag', result.stderr)
                    self.assertEqual((pushes, after), ([], registry))

    def test_installer_bytes_compare_a_served_file_with_the_staged_file(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'site').mkdir()
            (root / 'staged').mkdir()
            (root / 'staged/install.sh').write_bytes(b'#!/bin/sh\necho staged\n')
            command = [sys.executable, 'release/published.py', 'installer-bytes', '--version', '1.0.0',
                       '--served', str(root / 'site'), '--artifacts', str(root / 'staged')]
            (root / 'site/install.sh').write_bytes(b'#!/bin/sh\necho staged\n')
            result = subprocess.run(command, capture_output=True, text=True, timeout=machine_wait(30))
            self.assertEqual(result.returncode, 0, result.stderr)
            (root / 'site/install.sh').write_bytes(b'#!/bin/sh\necho changed\n')
            result = subprocess.run(command, capture_output=True, text=True, timeout=machine_wait(30))
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('differs from the staged install.sh', result.stderr)

    def test_pre_tag_check_reports_both_installer_hashes_on_mismatch(self):
        from release.local_server import server
        from release.smoke import environment
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            site = root / 'site'
            site.mkdir()
            candidate = root / 'install.sh'
            expected = b'#!/bin/sh\nexit 99\n'
            candidate.write_bytes(expected)
            with server(site) as base:
                command = [sys.executable, 'release/check_installer.py', str(candidate),
                           '--url', base + '/install.sh']
                for served in (expected, expected.replace(b'\n', b'\r\n')):
                    with self.subTest(served=served):
                        (site / 'install.sh').write_bytes(served)
                        result = subprocess.run(command, env=environment(root), capture_output=True, text=True, timeout=machine_wait(30))
                        if served == expected:
                            self.assertEqual(result.returncode, 0, result.stderr)
                        else:
                            self.assertNotEqual(result.returncode, 0)
                            self.assertIn('served SHA-256 ' + hashlib.sha256(served).hexdigest(), result.stderr)
                            self.assertIn('candidate SHA-256 ' + hashlib.sha256(expected).hexdigest(), result.stderr)

    def test_a_rehearsal_warns_about_another_installer_and_tells_an_unreachable_site_apart(self):
        from release.local_server import server
        from release.smoke import environment
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            site = root / 'site'
            site.mkdir()
            (site / 'install.sh').write_bytes(b'served\n')
            (root / 'install.sh').write_bytes(b'staged\n')
            hashes = [hashlib.sha256(data).hexdigest() for data in (b'served\n', b'staged\n')]
            with server(site) as base:
                for page, words in [('/install.sh', [*hashes, 'website must serve this file before the tag']),
                                    ('/absent.sh', ['could not be read', 'not compared'])]:
                    for rehearsal in (True, False):
                        with self.subTest(page=page, rehearsal=rehearsal):
                            summary = root / 'summary'
                            summary.write_text('')
                            result = subprocess.run(
                                [sys.executable, 'release/check_installer.py', str(root / 'install.sh'), '--url', base + page]
                                + ['--rehearsal'] * rehearsal, capture_output=True, text=True, timeout=machine_wait(30),
                                env={**environment(root), 'GITHUB_STEP_SUMMARY': str(summary)})
                            self.assertEqual(result.returncode == 0, rehearsal, result.stderr)
                            for word in words:
                                self.assertIn(word, summary.read_text() if rehearsal else result.stderr)
                            self.assertEqual('::warning::' in result.stdout, rehearsal)

    def test_public_installer_stops_before_running_different_bytes(self):
        from release.published import installer
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'install.sh').write_bytes(b'#!/bin/sh\necho staged\n')
            with patch('release.published.fetch', return_value=b'#!/bin/sh\necho changed\n') as fetched, \
                    patch('release.published.time.sleep'), patch('release.published.subprocess.run') as ran:
                with self.assertRaisesRegex(ValueError, 'differs from the staged'):
                    installer(root / 'run', '1.0.0', root)
            self.assertEqual(fetched.call_count, 12)
            ran.assert_not_called()

    def test_publisher_install_verifies_checksum_and_signature_before_writing_executable(self):
        from release.toolchain import install_mcp_publisher
        archive = io.BytesIO()
        with tarfile.open(fileobj=archive, mode='w:gz') as package:
            entry = tarfile.TarInfo('mcp-publisher')
            entry.size = 9
            package.addfile(entry, io.BytesIO(b'publisher'))
        data = archive.getvalue()
        pins = {'mcp-publisher': {'version': 'v1.8.1', 'archives': {
            'linux_amd64': hashlib.sha256(data).hexdigest()}}}
        for defect in ['checksum', 'signature', 'none']:
            with self.subTest(defect=defect), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                def download(url, timeout):
                    return io.BytesIO(b'wrong' if defect == 'checksum' else data)
                def verify(command, check):
                    self.assertEqual(command[:2], ['cosign', 'verify-blob'])
                    self.assertIn('--certificate-identity', command)
                    self.assertIn('https://github.com/modelcontextprotocol/registry/.github/workflows/release.yml@refs/tags/v1.8.1', command)
                    if defect == 'signature':
                        raise subprocess.CalledProcessError(1, command)
                with patch('release.toolchain.manifest', return_value=pins), patch('release.toolchain.platform.system', return_value='Linux'), patch('release.toolchain.platform.machine', return_value='x86_64'), patch('release.toolchain.Path.home', return_value=root), patch('release.toolchain.urllib.request.urlopen', side_effect=download), patch('release.toolchain.subprocess.run', side_effect=verify) as verifier, patch.dict(os.environ, {'GITHUB_PATH': str(root / 'path')}):
                    if defect == 'none':
                        install_mcp_publisher()
                        self.assertEqual((root / '.local/bin/mcp-publisher').read_bytes(), b'publisher')
                        self.assertEqual((root / 'path').read_text(), str(root / '.local/bin') + '\n')
                    else:
                        with self.assertRaises((ValueError, subprocess.CalledProcessError)):
                            install_mcp_publisher()
                        self.assertFalse((root / '.local/bin/mcp-publisher').exists())
                    self.assertEqual(verifier.call_count, 0 if defect == 'checksum' else 1)

    def test_package_index_check_waits_for_a_late_version_but_not_for_a_wrong_one(self):
        from contextlib import redirect_stderr
        from release.published import sha256, wait_for_pypi
        with tempfile.TemporaryDirectory() as temporary:
            staged = Path(temporary)
            wheel = staged / 'biomcp_python-1.0.0-py3-none-any.whl'
            wheel.write_bytes(b'wheel')
            right = {wheel.name: sha256(wheel)}
            offline = OSError('connection refused')
            for name, answers, waited, error in [
                    ('there', [right], 0, None),
                    ('late', [{}, offline, right], 30, None),
                    ('wrong', [{wheel.name: 'f' * 64}], 0, 'other content'),
                    ('extra file', [{**right, 'biomcp_python-1.0.0.tar.gz': 'e' * 64}], 0, 'other content'),
                    ('never', [{}] * 41, 600, 'waited 600 seconds .* does not list'),
                    ('unreadable', [offline] * 41, 600, 'waited 600 seconds .* could not be read')]:
                clock = [0]
                with self.subTest(name), patch('release.published.on_pypi', side_effect=answers) as read, \
                        patch('release.published.time.monotonic', side_effect=lambda: clock[0]), \
                        patch('release.published.time.sleep', side_effect=lambda s: clock.__setitem__(0, clock[0] + s)), \
                        redirect_stderr(io.StringIO()) as said:
                    if error:
                        with self.assertRaisesRegex(ValueError, error):
                            wait_for_pypi('biomcp-python', '1.0.0', staged)
                    else:
                        wait_for_pypi('biomcp-python', '1.0.0', staged)
                        self.assertIn(f'waited {waited} seconds', said.getvalue())
                    self.assertEqual((read.call_count, clock[0]), (len(answers), waited))

    def test_version_checker_rejects_successful_wrong_version(self):
        from release.published import check_version
        for output in ['biomcp 0.9.3\n', 'biomcp 1.0.0\nextra\n', '']:
            with self.assertRaises(ValueError):
                check_version(output, '1.0.0')
        check_version('biomcp 1.0.0\n', '1.0.0')


if __name__ == '__main__':
    unittest.main()
