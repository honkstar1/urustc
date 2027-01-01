#!/usr/bin/env python3
"""Link and run every x86_64-windows check on a Windows host.

    run_x86_64_windows.py URC [FIXTURE...]

Finds LLVM (LLVM_BIN, or the installed one), the MSVC libraries and headers
(VCToolsInstallDir, or vswhere) and the Windows SDK (WindowsSdkDir, or the
installed one), and sets the CPPGM_WINDOWS_ variables of the suite's README
that are not set already. Needs perl.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import shutil
import subprocess
import sys

SCRIPTS = Path(__file__).resolve().parent
PROGRAM_FILES = Path(os.environ.get('ProgramFiles', r'C:\Program Files'))
PROGRAM_FILES_X86 = Path(os.environ.get('ProgramFiles(x86)', r'C:\Program Files (x86)'))


def newest(folder):
    """The subfolder of `folder` with the highest version number."""
    versions = [entry for entry in folder.iterdir() if entry.is_dir() and entry.name[0].isdigit()]
    if not versions:
        raise SystemExit(f'No version folder in {folder}')
    return max(versions, key=lambda entry: [int(part) for part in entry.name.split('.') if part.isdigit()])


def llvm_bin():
    folder = Path(os.environ.get('LLVM_BIN') or PROGRAM_FILES / 'LLVM/bin')
    for tool in ('clang.exe', 'lld-link.exe'):
        if not (folder / tool).is_file():
            raise SystemExit(f'No {tool} in {folder}: set LLVM_BIN')
    return folder


def msvc():
    if os.environ.get('VCToolsInstallDir'):
        return Path(os.environ['VCToolsInstallDir'])
    vswhere = PROGRAM_FILES_X86 / 'Microsoft Visual Studio/Installer/vswhere.exe'
    if not vswhere.is_file():
        raise SystemExit('No vswhere.exe: set VCToolsInstallDir')
    found = subprocess.check_output(
        [vswhere, '-latest', '-products', '*', '-requires', 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64',
         '-property', 'installationPath'], text=True).strip()
    if not found:
        raise SystemExit('vswhere finds no MSVC: set VCToolsInstallDir')
    return newest(Path(found) / 'VC/Tools/MSVC')


def sdk_libraries():
    root = Path(os.environ.get('WindowsSdkDir') or PROGRAM_FILES_X86 / 'Windows Kits/10')
    version = os.environ.get('WindowsSDKLibVersion', '').strip('\\/')
    return root / 'Lib' / version if version else newest(root / 'Lib')


def environment():
    env = dict(os.environ)
    llvm = llvm_bin()
    tools = msvc()
    resource = Path(subprocess.check_output([llvm / 'clang.exe', '-print-resource-dir'], text=True).strip())
    # Paths that shellwords reads: forward slashes, quoted for their spaces.
    quoted = lambda path: f'"{path.as_posix()}"'
    env.setdefault('CPPGM_WINDOWS_LD', (llvm / 'lld-link.exe').as_posix())
    if not env.get('CPPGM_WINDOWS_LIB'):
        sdk = sdk_libraries()
        libraries = [tools / 'lib/x64', sdk / 'ucrt/x64', sdk / 'um/x64', resource / 'lib/windows']
        env['CPPGM_WINDOWS_LIB'] = ';'.join(path.as_posix() for path in libraries)
    env.setdefault('CPPGM_WINDOWS_CXX', ' '.join(
        [quoted(llvm / 'clang.exe'), '-isystem', quoted(resource / 'include'), '-isystem', quoted(tools / 'include')]))
    return env


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('compiler', type=Path)
    parser.add_argument('fixtures', nargs='*', help='fixtures below x86_64-windows, such as tests/abi/100-int128.t')
    parser.add_argument('--jobs', type=int, default=os.cpu_count())
    args = parser.parse_args()
    suite = SCRIPTS.parent / 'x86_64-windows'
    if not args.compiler.is_file():
        parser.error(f'No compiler {args.compiler}')
    perl = shutil.which('perl')
    if not perl:
        parser.error('perl is not on PATH')
    env = environment()
    fixtures = args.fixtures or sorted(
        path.relative_to(suite).as_posix() for path in (suite / 'tests').glob('*/*.t'))

    def check(fixture):
        return subprocess.run(
            [perl, '../scripts/check_x86_64_windows.pl', args.compiler.resolve().as_posix(), fixture],
            cwd=suite, env=env, capture_output=True, text=True, errors='replace')

    failed = []
    with ThreadPoolExecutor(args.jobs) as pool:
        for fixture, result in zip(fixtures, pool.map(check, fixtures)):
            # "linked" or "compiled" would mean that a tool is missing.
            weak = result.returncode == 0 and '(compiled)' in result.stdout and not fixture.endswith('compile.t')
            print(('ok  ' if result.returncode == 0 else 'BAD ') + fixture + (' (not run)' if weak else ''), flush=True)
            if result.returncode:
                failed.append(fixture)
                print((result.stdout + result.stderr)[-4000:], flush=True)
    print(f'{len(fixtures) - len(failed)} of {len(fixtures)} x86_64-windows checks passed')
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main())
