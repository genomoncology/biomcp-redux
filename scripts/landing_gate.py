"""Run the landing, handoff or full-suite checks and report stage costs."""
import subprocess
import sys
import time

# Rights, audit and secrets take seconds and need no build, so they stop a bad
# change before pre-job runs the script tests and compiles. The first-read check proves
# the documented examples and first read against the debug binary pre-job builds. Changed-library-tests
# runs the library tests of the crates the branch changed, so a ticket's own tests run (0914).
# Changed-tool-proofs runs the tooling proofs the branch changed, so a broken proof fails the
# gate; the full suite runs them all (0944). Changed-schema-release-check compares the reply
# schemas with the release baseline when the branch changed their inputs; the full suite
# always compares (0997). The full suite also runs mcp-interop, which the landing gate runs inside
# pre-job, so a release checks the skill the way real MCP clients see it (1415). The full suite
# also runs the landing gate's reach check and site build, so the backstop run, which runs it on
# landed main, covers every landing stage (1455).
# In landing order. True marks stages that also run at handoff.
LANDING = (
    ('rights', False),
    ('audit', False),
    ('secrets', True),
    ('pre-job', False),
    ('first-read-check', False),
    ('workflow-lint', False),
    ('cases', True),
    ('changed-tool-proofs', True),
    ('changed-library-tests', True),
    ('changed-schema-release-check', False),
    ('site-build', False),
)
# At landing these targets run inside pre-job's check-cheap.
HANDOFF_PRECHECKS = ('fmt', 'ratchets', 'lint-workspace', 'lint-tools')
FULL = ('audit', 'secrets-full', 'pre-job', 'mcp-interop', 'workflow-lint', 'docs-check',
        'tensor-proto-check', 'library-tests', 'schema-release-check', 'tool-proofs', 'reach-check',
        'site-build', 'coverage')


def main():
    mode = sys.argv[1:]
    if mode == ['--handoff']:
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip()
        print(f'handoff commit={commit}', flush=True)
        stages = (*HANDOFF_PRECHECKS, *(stage for stage, at_handoff in LANDING if at_handoff))
    elif mode == ['--full']:
        stages = FULL
    else:
        stages = (stage for stage, _ in LANDING)
    started = time.monotonic()
    status = 0
    try:
        for stage in stages:
            # Coverage's prerequisites were timed above in this same run.
            options = ['-o', 'docs-check', '-o', 'library-tests'] if stage == 'coverage' else []
            status = subprocess.run([sys.executable, 'scripts/timed_stage.py', stage,
                                     'make', '--no-print-directory', *options, stage]).returncode
            if status:
                return status
        return 0
    finally:
        print(f'gate total_seconds={time.monotonic() - started:.3f} exit={status}', flush=True)


if __name__ == '__main__':
    raise SystemExit(main())
