"""Check that the public installer matches the release candidate before publication."""
import argparse
import hashlib
import os
from pathlib import Path
import sys
import urllib.request


def warn(message):
    """Tell a rehearsal's reader in the run's summary, and let the rehearsal go on."""
    print('::warning::' + message)
    with open(os.environ['GITHUB_STEP_SUMMARY'], 'a') as summary:
        summary.write('**Warning:** ' + message + '\n')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('candidate', type=Path, help='Path to the candidate install.sh')
    parser.add_argument('--url', default='https://biomcp.org/install.sh',
                        help='Installer URL (default: %(default)s)')
    parser.add_argument('--rehearsal', action='store_true',
                        help='Warn in the run summary instead of failing; never for a release tag')
    args = parser.parse_args()
    fail = warn if args.rehearsal else sys.exit
    try:
        candidate = args.candidate.read_bytes()
    except OSError as error:
        sys.exit(f'Installer check failed: {error}')
    try:
        with urllib.request.urlopen(args.url, timeout=30) as response:
            served = response.read()
    except (OSError, ValueError) as error:
        return fail(f'The installer at {args.url} could not be read, so it was not compared: {error}')
    if served != candidate:
        return fail(f'Installer mismatch at {args.url}: served SHA-256 {hashlib.sha256(served).hexdigest()}, '
                    f'candidate SHA-256 {hashlib.sha256(candidate).hexdigest()} ({args.candidate}). '
                    'The website must serve this file before the tag.')
    print(f'Installer at {args.url} matches {args.candidate}')


if __name__ == '__main__':
    main()
