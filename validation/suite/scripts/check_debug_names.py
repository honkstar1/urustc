#!/usr/bin/env python3
"""Optimized code is the same with and without debug records that state names.

usage: check_debug_names.py LOWIROPT [--objects CPPGM] FOLDER...

A folder is named for its level, `o1` to `o3`. Every input in it is optimized without records, and with a
`debug_unit`, a line for each instruction, a variable for each slot and a name for each function. Without
the records the two outputs are equal. Each function that is left keeps its name and has lines.

With `--objects` the output is an object file of CPPGM, and `strip` takes the records from it.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

UNIT = '''debug_unit 28 "code.rs" "a compiler" "/build"
debug_space 1 0 "code"
debug_type 1 1 4 0 0 0 4 0 0 0 "u32"
'''
RECORD = re.compile(r'^debug_\w+ .*\n', re.M)
LOCATION = re.compile(r' !dbg\([^)]*\)')
FUNCTION = re.compile(r'^function (@[^\s(]+)', re.M)


def described(text):
    """LowIR `text` with all records."""
    lines, records, function, slots, number = [], [], None, 0, 0
    for line in text.splitlines():
        word = line.split(maxsplit=1)[0] if line.strip() else ''
        if start := FUNCTION.match(line):
            function, slots = start.group(1), 0
            records.append(f'debug_function {function} 1 "{function[1:]}"')
            number += 1
            line = f'{line.rstrip().removesuffix("{").rstrip()} !dbg(code.rs, {number}, 1) {{'
        elif word == '}':
            function = None
        elif function and word == 'slot':
            records.append(f'debug_local {function} {slots} 1 0 "v{slots}" !dbg(code.rs, {number}, 9)')
            slots += 1
        elif function and word and word not in ('block', 'code_label'):
            number += 1
            line = f'{line.rstrip()} !dbg(code.rs, {number}, 5)'
        lines.append(line)
    target = [lines.pop(0) + '\n'] if lines[0].startswith('target ') else []
    return ''.join(target) + UNIT + '\n'.join(lines + records) + '\n'


def run(*command):
    """The exit status of `command` and what it says."""
    result = subprocess.run(command, capture_output=True, text=True)
    return result.returncode, result.stderr.strip()


class Text:
    """The optimizer's own output."""

    def __init__(self, tool):
        self.tool = tool

    def make(self, source, level, result):
        return run(self.tool, f'-{level}', '-o', result, source)

    def compare(self, plain, full):
        found = full.read_text()
        if LOCATION.sub('', RECORD.sub('', found)).split() != plain.read_text().split():
            return 'debug records change the code'
        functions = set(FUNCTION.findall(found))
        if functions != set(re.findall(r'^debug_function (@\S+)', found, re.M)):
            return 'a function has lost its name'
        if functions and not LOCATION.search(found):
            return 'the lines are lost'
        return None


class Objects:
    """Object files."""

    def __init__(self, tool):
        self.tool = tool

    def make(self, source, level, result):
        return run(self.tool, '-c', '-ffunction-sections', f'-{level}', '-o', result, source)

    def compare(self, plain, full):
        if b'.debug_line' not in full.read_bytes():
            return 'the lines are lost'
        for file in (plain, full):
            status, message = run('strip', '--strip-debug', file)
            if status:
                return message
        return None if plain.read_bytes() == full.read_bytes() else 'debug records change the code'


def check(reader, kind, folder, test):
    """What is wrong with the code of `test`, or None. LOWIROPT `reader` puts it in the usual form."""
    level = folder.name.upper()
    with tempfile.TemporaryDirectory() as scratch:
        plain, full = Path(scratch, 'plain.lowir'), Path(scratch, 'full.lowir')
        # The tool writes each instruction on a line of its own.
        if run(reader, '-O0', '-o', plain, test.resolve())[0]:
            return None
        text = LOCATION.sub('', RECORD.sub('', plain.read_text()))
        plain.write_text(text)
        full.write_text(described(text))
        first, second = plain.with_suffix('.out'), full.with_suffix('.out')
        if kind.make(plain, level, first)[0]:
            return None
        status, message = kind.make(full, level, second)
        return f'refused with debug records: {message}' if status else kind.compare(first, second)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('lowiropt', type=Path)
    parser.add_argument('--objects', type=Path, metavar='CPPGM')
    parser.add_argument('folders', type=Path, nargs='+')
    args = parser.parse_args()
    reader = args.lowiropt.resolve()
    kind = Objects(args.objects.resolve()) if args.objects else Text(reader)
    tests = [(folder, test) for folder in args.folders for test in sorted(folder.glob('*.t'))]
    with ThreadPoolExecutor(int(os.environ.get('JOBS') or os.cpu_count())) as workers:
        results = list(workers.map(lambda test: check(reader, kind, *test), tests))
    for (_, test), wrong in zip(tests, results):
        if wrong:
            print(f'{test}: {wrong}')
    failed = sum(map(bool, results))
    print(f'debug names: {len(tests) - failed}/{len(tests)} inputs have the same code')
    sys.exit(bool(failed))


if __name__ == '__main__':
    main()
