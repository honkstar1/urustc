"""Debug information: what GDB shows in programs, and what is in the files.

A line that a case stops at has a mark in the source, `// [name]`. The case says what a debugger
shows there: the function and its callers, every variable that the code can name, and the values
and types of some expressions.
"""
import json
from pathlib import Path
import re
import shutil
import struct

from installed import HERE, Failure, clean_environment, compile_program, execute, install, shown

# Variables that the syntax stands for, such as the iterator of a `for` loop. A compiler may show them.
IMPLIED = {'iter', 'args', 'next', 'residual', 'val', 'left_val', 'right_val', '_task_context'}
LOADED = 2


def sections(path):
    """The name, flags and bytes of each section of a 64-bit ELF file."""
    data = path.read_bytes()
    start, = struct.unpack_from('<Q', data, 40)
    size, count, names = struct.unpack_from('<HHH', data, 58)
    headers = [struct.unpack_from('<IIQQQQ', data, start + at * size) for at in range(count)]
    texts = headers[names][4]
    for name, kind, flags, _, offset, length in headers[1:]:
        name = data[texts + name:data.index(b'\0', texts + name)].decode()
        # Zeros take no room in the file.
        yield name, flags, str(length).encode() if kind == 8 else data[offset:offset + length]


def debugging(path):
    """The sections for debuggers."""
    return {name: data for name, _, data in sections(path) if name.startswith('.debug')}


def loaded(path):
    """What of a program is in memory as it runs."""
    return [(name, data) for name, flags, data in sections(path) if flags & LOADED]


def line_of(source, mark):
    """The line with the mark `mark`."""
    lines = [at for at, line in enumerate(source.read_text().splitlines(), 1) if f'// [{mark}]' in line]
    if len(lines) != 1:
        raise Failure(f'{source.name} has {len(lines)} marks {mark}')
    return lines[0]


def agree(what, found, expected):
    if found != expected:
        raise Failure(f'{what}: {found!r}, expected {expected!r}')


class Suite:
    def __init__(self, lesson):
        tests = lesson.group / 'tests'
        self.programs = tests / 'programs'
        self.outcomes = json.loads((tests / 'outcomes.json').read_bytes())
        self.driver = install(lesson.compiler)

    def build(self, sources, folder, *options):
        """The program of the last of `sources`, a crate each. One in a folder is compiled there."""
        shutil.copytree(self.programs, folder / 'programs', dirs_exist_ok=True)
        externs, output = [], None
        for source in sources:
            last = source == sources[-1]
            inside, _, path = source.rpartition('/') if '/src/' not in source else source.partition('/')
            name = inside or Path(path).stem
            output = folder / (f'{name}.out' if last else f'lib{name}.rlib')
            compile_program([self.driver, '--edition=2024', '-Awarnings', *options, *externs,
                             f"--crate-type={'bin' if last else 'lib'}", '--crate-name', name, path,
                             '-o', output], folder / 'programs' / inside)
            externs += ['--extern', f'{name}={output}']
        return output

    def place(self, case, stop):
        """What GDB is told of a stop's place, its line, and that of the call if the stop has it."""
        file, _, mark = stop['at'].rpartition('#')
        source = self.programs / (file or case['sources'][-1])
        line, call = line_of(source, mark), line_of(source, stop['from']) if 'from' in stop else None
        return stop.get('function') or f'{source.name}:{line}', line, call

    def look(self, case, folder):
        """What GDB finds at the stops of a case."""
        gdb = shutil.which('gdb')
        if gdb is None:
            raise Failure('GDB, which shows the debug information, is not installed')
        options = [option.replace('FOLDER', str(folder)) for option in case.get('options', ())]
        program = self.build(case['sources'], folder, '-Cdebuginfo=2', *options)
        session, seen = folder / 'session', folder / 'seen'
        session.write_text(json.dumps([stop | {'place': self.place(case, stop)[0]} for stop in case['stops']]))
        result = execute([gdb, '-batch', '-nx', '-x', HERE / 'debugger_session.py', program], folder,
                         clean_environment(SESSION=str(session), SEEN=str(seen)))
        if not seen.exists():
            raise Failure(f'GDB failed: {shown(result.stderr[-300:])}')
        return json.loads(seen.read_text())

    def session(self, case, folder):
        """Compares what GDB finds with the case."""
        for stop, found in zip(case['stops'], self.look(case, folder)):
            try:
                if 'error' in found:
                    raise Failure(found['error'])
                self.compare(stop, found, self.place(case, stop)[1:], folder)
            except Failure as failure:
                raise Failure(f"at {stop['at']}: {failure}") from None

    def compare(self, stop, found, lines, folder):
        line, call = lines
        agree('the line', found['line'], line)
        if call is not None:
            agree('the line of the call', found['from'], call)
        if 'file' in stop:
            agree('the source file', found['file'], stop['file'].replace('FOLDER', str(folder)))
        callers = stop.get('callers', [])
        if len(found['callers']) < len(callers) or not all(map(re.fullmatch, callers, found['callers'])):
            raise Failure(f"the functions: {found['callers']}, expected {callers}")
        if 'variables' in stop:
            own = {name: value for name, value in found['variables'].items() if name not in IMPLIED}
            for name in sorted(own.keys() | stop['variables'].keys()):
                agree(f'the variable {name}', own.get(name), stop['variables'].get(name))
        for kind in ('values', 'types'):
            for expression, wanted in stop.get(kind, {}).items():
                agree(f'the {kind[:-1]} of {expression}', found[kind][expression], wanted)


def without(suite, folder):
    """A program has debug information if it is asked for and not removed again."""
    asked = '-Cdebuginfo=2'
    for options, expected in (((), False), ((asked, '-Cdebuginfo=0'), False), ((asked, '-Cstrip=debuginfo'), False),
                              ((asked,), True), (('-g',), True), (('-Cdebuginfo=line-tables-only',), True)):
        found = debugging(suite.build(['scopes.rs'], folder, *options))
        agree(f"there are sections with {' '.join(options) or 'no option'}", bool(found), expected)


def same_code(suite, folder, source, level):
    """Debug information of an optimized program changes nothing that runs."""
    options = (f'-Copt-level={level}', '-Clink-arg=-Wl,--build-id=none')
    first = loaded(suite.build([source], folder, *options))
    for debug in ('1', '2'):
        other = loaded(suite.build([source], folder, *options, f'-Cdebuginfo={debug}'))
        agree(f'the sections with -Cdebuginfo={debug}', [name for name, _ in other], [name for name, _ in first])
        agree(f'sections that differ with -Cdebuginfo={debug}',
              [name for (name, one), (_, two) in zip(first, other) if one != two], [])


def unit(suite, folder):
    """What debuggers and other tools are told of the crate."""
    program = suite.build(['scopes.rs'], folder, '-Cdebuginfo=2')
    result = execute(['readelf', '--wide', '--debug-dump=info', '--dwarf-depth=1', program], folder,
                     clean_environment())
    units = [unit for unit in result.stdout.decode().split('Compilation Unit')[1:] if 'scopes.rs' in unit]
    agree('units of the source file', len(units), 1)
    for attribute, pattern in (('name', r'scopes\.rs'), ('language', r'\(Rust\)'), ('producer', r'\S'),
                               ('comp_dir', re.escape(str(folder / 'programs')) + '$')):
        if not re.search(rf'DW_AT_{attribute}\s*:.*{pattern}', units[0], re.M):
            raise Failure(f'the unit has no right DW_AT_{attribute}: {units[0][:900]}')
    printers = debugging(program).get('.debug_gdb_scripts')
    agree('.debug_gdb_scripts', printers, b'\x01gdb_load_rust_pretty_printers.py\0')


def entry(suite, folder):
    """GDB knows where the program begins for its author: `start` stops there, and the stack ends there."""
    program = suite.build(['scopes.rs'], folder, '-Cdebuginfo=2')
    result = execute(['gdb', '-batch', '-nx', '-ex', 'start', '-ex', 'backtrace', program], folder,
                     clean_environment())
    frames = [line for line in result.stdout.decode().splitlines() if line.startswith('#')]
    agree('the stack after `start`', frames, [f"#0  scopes::main () at scopes.rs:{line_of(suite.programs / 'scopes.rs', 'begin')}"])


def archives(suite, folder):
    """`readelf` finds the debug information in both kinds of archive."""
    for kind in ('rlib', 'staticlib'):
        archive = folder / f'libfar.{kind}'
        compile_program([suite.driver, '--edition=2024', '-g', f'--crate-type={kind}', '--crate-name=far',
                         suite.programs / 'far.rs', '-o', archive], folder)
        result = execute(['readelf', '--wide', '--sections', archive], folder, clean_environment())
        if result.returncode or b'Error' in result.stderr:
            raise Failure(f'readelf cannot read the {kind}: {shown(result.stderr)}')
        if b'.debug_info' not in result.stdout:
            raise Failure(f'the {kind} has no debug information')


def debugger(lesson):
    """The checks of the debug information lesson."""
    suite = Suite(lesson)
    for case in suite.outcomes['sessions']:
        yield f"sessions/{case['name']}", lambda folder, case=case: suite.session(case, folder)
    for source in suite.outcomes['same_code']:
        for level in '123':
            yield (f'same-code/{source}-O{level}',
                   lambda folder, source=source, level=level: same_code(suite, folder, source, level))
    for name, check in (('asked-for', without), ('unit', unit), ('entry', entry), ('archives', archives)):
        yield f'files/{name}', lambda folder, check=check: check(suite, folder)
