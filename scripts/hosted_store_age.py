"""Build the store check against the exact libraries built for the live check."""
import os
from pathlib import Path
import subprocess

SOURCE = Path(__file__).with_suffix('.rs')
DEPENDENCIES = ('biomcp_fetch', 'biomcp_query', 'rusqlite')


def build_age_check(libraries, folder, *, test=False):
    missing = set(DEPENDENCIES) - libraries.keys()
    if missing:
        raise ValueError('missing build artifacts: ' + ', '.join(sorted(missing)))
    executable = Path(folder) / ('hosted-store-age.exe' if os.name == 'nt' else 'hosted-store-age')
    command = [os.environ.get('RUSTC', 'rustc'), '--edition=2024', '-D', 'warnings']
    if test:
        command.append('--test')
    dependency_dirs = {str(Path(libraries[name]).parent) for name in DEPENDENCIES}
    for directory in sorted(dependency_dirs):
        command.extend(('-L', 'dependency=' + directory))
    for name in DEPENDENCIES:
        command.extend(('--extern', f'{name}={libraries[name]}'))
    result = subprocess.run([*command, SOURCE, '-o', executable], check=False)
    if result.returncode:
        raise ValueError('could not build the hosted store age check')
    return executable
