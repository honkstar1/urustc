"""Compile for another target than this computer's, link with its linker, and run its programs.

Cargo's variables `CARGO_TARGET_<TARGET>_LINKER` and `CARGO_TARGET_<TARGET>_RUNNER` name the
tools. Without them the usual ones are looked for. A computer of the target needs neither.
"""
import itertools
import json
import os
from pathlib import Path
import re
import shutil
import sys
import tempfile

from cargo_suite import Pinned, plain, same
from installed import (HERE, HOST, WINDOWS, Failure, Target, clean_environment, compile_program, digest,
                       execute, has_interface, hosted, install_for, shown, work_folder)

# Modules for WASI are linked by the compiler itself.
LINKERS = {
    'aarch64-unknown-linux-gnu': (
        ['aarch64-linux-gnu-gcc'], ['clang', '--target=aarch64-linux-gnu', '-fuse-ld=lld']),
    'x86_64-unknown-linux-gnu': (
        ['x86_64-linux-gnu-gcc'], ['clang', '--target=x86_64-linux-gnu', '-fuse-ld=lld']),
    # LLVM's linker for macOS, with a folder that names the functions of its C library.
    **{f'{name}-apple-darwin': (
        ['clang', f'--target={name}-apple-darwin', '-mlinker-version=907', '-fuse-ld=lld',
         '-isysroot', str(HERE / 'macos')],) for name in ('aarch64', 'x86_64')},
    'x86_64-pc-windows-gnu': (['x86_64-w64-mingw32-gcc'],)}
RUNNERS = {'aarch64-unknown-linux-gnu': (['qemu-aarch64', '-L', '/usr/aarch64-linux-gnu'],),
           'x86_64-unknown-linux-gnu': (['qemu-x86_64', '-L', '/usr/x86_64-linux-gnu'],),
           # The folder that a program starts in is the only one it may open.
           **dict.fromkeys(('wasm32-wasip1', 'wasm32-unknown-unknown'), (['wasmtime', 'run', '--dir=.'],)),
           'x86_64-pc-windows-gnu': (['wine'],)}
# How a C program is compiled and linked for a target whose linker is no C compiler.
COMPILERS = {'wasm32-wasip1': (['$WASI_SDK_PATH/bin/clang', '--target=wasm32-wasip1'],)}
# Wasmtime's status for a module that a trap ended, and what Wine keeps of Windows' for a process
# that ends itself at once, 0xc0000409.
ABORTS = {'wasm32-wasip1': 134, 'wasm32-unknown-unknown': 134, 'x86_64-pc-windows-gnu': 9}


def tool(target, kind, usual):
    """The command that a variable of Cargo names, or the first of the usual ones here, by its path:
    a program runs without any variable, so without `PATH` too."""
    variable = f"CARGO_TARGET_{target.upper().replace('-', '_')}_{kind}"
    named = os.environ.get(variable)
    for command in [named.split()] if named else usual:
        if path := shutil.which(command[0]):
            return [path, *command[1:]]
    names = ' or '.join(command[0] for command in usual)
    raise Failure(f'programs for {target} need {names}, or another command in {variable}')


def tools(name):
    """How programs for the target `name` are linked and run."""
    if name == HOST.name:
        return HOST
    linking = ()
    if name in LINKERS:
        linker, *options = tool(name, 'LINKER', LINKERS[name])
        linking = (f'-Clinker={linker}', *(f'-Clink-arg={option}' for option in options))
    if name.endswith('-apple-darwin') and HOST.name.endswith('-linux-gnu'):
        runner = mac_runner(name)
    else:
        runner = tuple(tool(name, 'RUNNER', RUNNERS[name]))
        if runner[0].endswith('/wine'):
            # Programs run without any variable, but Wine needs a folder of its own. It says nothing.
            # Each program is moved first, as Windows does.
            prefix = work_folder() / 'windows'
            prefix.mkdir(parents=True, exist_ok=True)
            runner = (sys.executable, str(HERE / 'windows/run.py'),
                      '/usr/bin/env', f'WINEPREFIX={prefix}', 'WINEDEBUG=-all',
                      'WINEDLLOVERRIDES=winedbg.exe,winemenubuilder.exe,mscoree,mshtml=d', *runner)
    direct = (name.endswith(('-apple-darwin', '-windows-gnu')) and
              name.split('-')[0] == HOST.name.split('-')[0])
    return Target(name, linking, runner, ABORTS.get(name, HOST.abort), direct)


def mac_runner(name):
    """The command that runs a program for macOS on Linux: `macos/run.c`, compiled for the program's
    processor, which an emulator runs if it is not this computer's."""
    if f"CARGO_TARGET_{name.upper().replace('-', '_')}_RUNNER" in os.environ:
        return tuple(tool(name, 'RUNNER', ()))
    linux = tools(name.replace('apple-darwin', 'unknown-linux-gnu'))
    source = HERE / 'macos/run.c'
    program = work_folder() / 'macos' / digest(source.read_bytes(), name.encode())[:20]
    if not program.exists():
        program.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=program.parent) as temp:
            built = Path(temp) / 'run'
            result = execute([*c_compiler(linux), '-O1', '-rdynamic', source, '-o', built,
                              '-Wl,--no-as-needed', '-lm', '-lgcc_s'], temp, clean_environment())
            if result.returncode:
                raise Failure(f'{source.name} does not compile: {shown(result.stderr)}')
            built.rename(program)
    return (*linux.runner, str(program))


def other_target(driver, target, folder):
    """A library for one target is refused in a program for the other."""
    known = (HOST.name, target.name)
    if target == HOST:
        # Such a computer has the libraries of its own target alone.
        linux = Target('x86_64-unknown-linux-gnu', (), ())
        known = (HOST.name, linux.name)
        install_for(driver, linux)
    (folder / 'part.rs').write_text('pub fn one() -> u32 { 1 }\n')
    (folder / 'main.rs').write_text('fn main() { std::process::exit(part::one() as i32) }\n')
    compile_program([driver, '--crate-type=rlib', 'part.rs'], folder)
    compile_program([driver, f'--target={known[1]}', '--extern=part=libpart.rlib', 'main.rs'], folder,
                    status=1, message=f"couldn't find crate `part` with expected target triple {known[1]}")


def c_compiler(target):
    if target == HOST and not WINDOWS:
        return ['cc']
    if target.name in COMPILERS:
        return tool(target.name, 'CC', [[os.path.expandvars(word) for word in command]
                                        for command in COMPILERS[target.name]])
    options = []
    if target.name.endswith('-apple-darwin'):
        options = ['-mmacosx-version-min=11.0']
    if '-windows-' in target.name:
        # Without a table of base relocations, which some GNU linkers write wrong. The compiler repairs
        # only what it links itself.
        options = ['-Wl,--disable-reloc-section']
    return [*tool(target.name, 'LINKER', LINKERS[target.name]), *options]


def from_c(driver, target, source, folder):
    """A C program uses a static library, and is linked with what the compiler says that it needs. On Windows it
    uses a shared one too, by the file that the compiler has the linker write beside it."""
    kinds = [('staticlib', ['--print=native-static-libs=needs'], ['liblib.a', '@needs'])]
    if target.suffix:
        kinds.append(('cdylib', target.linking, ['liblib.dll.a']))
    for level, (kind, options, libraries) in itertools.product('03', kinds):
        compile_program([driver, f'--target={target.name}', '--edition=2024', f'--crate-type={kind}',
                         f'-Copt-level={level}', *options, source / 'lib.rs'], folder)
        compile_program([*c_compiler(target), source / 'main.c', *libraries, '-o', f'program{target.suffix}'], folder)
        result = execute([*target.runner, folder / f'program{target.suffix}', 'sea', 'river'], folder,
                         clean_environment())
        if result.returncode:
            raise Failure(f'the C program exited {result.returncode}: {shown(result.stderr)}')
        # Windows' C library ends a line with two bytes.
        same(f'the C program with a {kind} at -O{level}', (source / 'expected.txt').read_text(),
             result.stdout.decode().replace('\r\n', '\n'))


def own_startup(driver, target, folder):
    """A build may name the startup code and the C library itself, as objects and archives for the linker."""
    library = Path(os.environ['WASI_SDK_PATH']) / 'share/wasi-sysroot/lib' / target.name
    (folder / 'main.rs').write_text('fn main() { println!("{}", std::env::args().count()) }\n')
    arguments = ['-Clink-self-contained=no', f'-Clink-arg={library}/libc.a', '-Clink-args=-z stack-size=65536', 'main.rs']
    compile_program([driver, f'--target={target.name}', f'-Clink-arg={library}/crt1-command.o', *arguments], folder)
    result = execute([*target.runner, folder / 'main.wasm'], folder, clean_environment())
    same('the program', '1\n', result.stdout.decode())
    compile_program([driver, f'--target={target.name}', *arguments], folder, status=1, message='_start')


def two_modules(driver, target, source, folder):
    """A module imports the functions or the memory of another one, which the host starts first."""
    linked = json.loads((source / 'link.json').read_bytes())
    for level in '03':
        command = [driver, f'--target={target.name}', '--edition=2024', f'-Copt-level={level}']
        compile_program([*command, '--crate-type=cdylib', '-o', 'lib.wasm', source / 'lib.rs'], folder)
        command += ['-Clinker-flavor=wasm-ld', *(f'-Clink-arg={argument}' for argument in linked['arguments'])]
        compile_program([*command, '-o', 'main.wasm', source / 'main.rs'], folder)
        result = execute([*target.runner, f"--preload={linked['name']}={folder}/lib.wasm", folder / 'main.wasm'],
                         folder, clean_environment())
        if result.returncode:
            raise Failure(f'the modules exited {result.returncode}: {shown(result.stderr)}')
        same(f'the modules at -O{level}', linked['stdout'], result.stdout.decode())
        for name in ('lib', 'main'):
            has_interface(folder / f'{name}.wasm', linked[name])
        for argument, message in linked['refused'].items():
            compile_program([*command, f'-Clink-arg={argument}', '-o', 'main.wasm', source / 'main.rs'], folder,
                            status=1, message=message)


def c_module(driver, target, source, folder):
    """A module that a C compiler links with a static library, and with no other."""
    clang = [os.path.expandvars('$WASI_SDK_PATH/bin/clang'), f'--target={target.name}', '-nostdlib', '-Wl,--no-entry']
    for level in '03':
        compile_program([driver, f'--target={target.name}', '--edition=2024', '--crate-type=staticlib',
                         f'-Copt-level={level}', source / 'lib.rs'], folder)
        compile_program([*clang, source / 'main.c', 'liblib.a', '-o', 'main.wasm'], folder)
        result = execute([*target.runner, '--invoke', 'both', folder / 'main.wasm', '100'], folder, clean_environment())
        same(f'the C module at -O{level}', '190400\n', result.stdout.decode())


INTERPRETED = {
    'call', 'drop', 'end', 'return', 'global.get', 'global.set', 'local.get', 'local.set', 'local.tee',
    'i32.const', 'i32.add', 'i32.sub', 'i32.and', 'i64.const', 'i64.add', 'i64.sub', 'i64.and',
    'i32.load', 'i32.load8_u', 'i32.load8_s', 'i32.store', 'i32.store8', 'i64.store', 'f64.store'}


def described(driver, target, source, folder):
    """Functions that the interpreter of wasm-bindgen runs have only instructions that it knows."""
    for level in '0123':
        compile_program([driver, f'--target={target.name}', '--edition=2024', '--crate-type=lib', '--emit=obj',
                         f'-Copt-level={level}', '-o', 'lib.o', source / 'lib.rs'], folder)
        listing = execute([os.path.expandvars('$WASI_SDK_PATH/bin/llvm-objdump'), '-d', '--no-show-raw-insn',
                           folder / 'lib.o'], folder, clean_environment()).stdout.decode()
        for name in ('of_words', 'of_numbers'):
            code = re.search(rf'<{name}>:\n(.*?)(?:\n\n|\Z)', listing, re.DOTALL)
            found = set(re.findall(r'^ *[0-9a-f]+: *\t? *([a-z][a-z0-9_.]*)(?:\s|$)', code[1], re.MULTILINE)) if code else set()
            if 'call' not in found:
                raise Failure(f'the object at -O{level} has no code of {name}')
            if found - INTERPRETED:
                raise Failure(f"{name} at -O{level} has {', '.join(sorted(found - INTERPRETED))}")


RECORDER = """#!{python}
import os, sys
open('arguments', 'w').write(' '.join([*sys.argv[1:], os.environ.get('ZERO_AR_DATE', '')]))
open(sys.argv[sys.argv.index('-o') + 1], 'w').close()
"""
FRAMEWORKS = """
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFAbsoluteTimeGetCurrent() -> f64;
}
#[link(name = "z")]
unsafe extern "C" {
    fn crc32(start: u64, bytes: *const u8, count: u32) -> u64;
}
#[unsafe(no_mangle)]
pub extern "C" fn both() -> f64 {
    unsafe { CFAbsoluteTimeGetCurrent() + crc32(0, std::ptr::null(), 0) as f64 }
}
fn main() {
    both();
}
"""


def macos_link(driver, target, folder):
    """What the linker is asked for: the processor, the first system that the program runs on, frameworks,
    and no code that nothing uses. A program that records its arguments stands in for it."""
    linker = folder / 'cc'
    linker.write_text(RECORDER.format(python=sys.executable))
    linker.chmod(0o755)
    (folder / 'main.rs').write_text(FRAMEWORKS)
    arm = target.name.startswith('aarch64')
    processor, first = ('arm64', '11.0') if arm else ('x86_64', '10.12')
    # A system older than the target's first one is not asked for.
    for asked, version in ((None, first), ('13.4', '13.4'), ('10.4', first)):
        env = clean_environment(**({'MACOSX_DEPLOYMENT_TARGET': asked} if asked else {}))
        printed = compile_program([driver, f'--target={target.name}', '--print=deployment-target'], folder, env)
        same('the deployment target', f'MACOSX_DEPLOYMENT_TARGET={version}\n', printed.stdout.decode())
        for kind, more in (('bin', ()), ('cdylib', ('-dynamiclib', '-exported_symbols_list'))):
            compile_program([driver, f'--target={target.name}', f'-Clinker={linker}', f'--crate-type={kind}',
                             '-Lframework=parts', '-lframework=Cocoa', '-Clink-arg=-Wl,-x', 'main.rs'], folder, env)
            told = (folder / 'arguments').read_text().replace('-F parts', '-Fparts')
            for part in (f'-arch {processor}', f'-mmacosx-version-min={version}.0', '-nodefaultlibs', '-lz',
                         '-framework CoreFoundation', '-framework Cocoa', '-Fparts', '-Wl,-dead_strip',
                         '-lSystem', '-Wl,-x', *more):
                if part not in told:
                    raise Failure(f'the linker is not told {part!r}: {told}')
            if not told.endswith(' 1'):
                raise Failure('the linker would write dates into its output: ZERO_AR_DATE is not 1')
    compile_program([driver, f'--target={target.name}', '--print=deployment-target'], folder,
                    clean_environment(MACOSX_DEPLOYMENT_TARGET='new'), status=1, message='MACOSX_DEPLOYMENT_TARGET')
    for option in ('-Lframework=parts', '-lframework=Cocoa', '--print=deployment-target'):
        compile_program([driver, '--target=x86_64-unknown-linux-gnu', option, 'main.rs'], folder, status=1,
                        message='Apple targets')


WINDOWS_RECORDER = """import sys
told = ' '.join(sys.argv[1:])
lists = [open(arg).read() for arg in sys.argv[1:] if arg.endswith('.def')]
open('arguments', 'w').write('\\n'.join([told, *lists]))
output = sys.argv[sys.argv.index('-o') + 1]
open(output, 'w').close()
"""
SHARED = """
#[link(name = "z")]
unsafe extern "C" {
    fn crc32(start: u32, bytes: *const u8, count: u32) -> u32;
}
#[unsafe(no_mangle)]
pub extern "C" fn sum() -> u32 {
    unsafe { crc32(0, std::ptr::null(), 0) }
}
#[unsafe(no_mangle)]
pub static LEVEL: u32 = 5;
fn main() {
    sum();
}
"""


def windows_link(driver, target, folder):
    """What the linker is asked for: a program that can be anywhere, the C library in an order that works, and
    for a DLL the list of what it shows and the file that others are linked with."""
    linker = folder / ('cc.bat' if WINDOWS else 'cc')
    script = folder / 'record.py'
    script.write_text(WINDOWS_RECORDER)
    linker.write_text(f'@"{sys.executable}" "{script}" %*\n' if WINDOWS else
                      f'#!/bin/sh\nexec "{sys.executable}" "{script}" "$@"\n')
    linker.chmod(0o755)
    (folder / 'main.rs').write_text(SHARED)
    library = ('-shared', '-Wl,--out-implib=libmain.dll.a', '-o main.dll', 'EXPORTS\n', '"sum"\n', '"LEVEL" DATA\n')
    for kind, more in (('bin', ('-o main.exe',)), ('cdylib', library)):
        compile_program([driver, f'--target={target.name}', f'-Clinker={linker}', f'--crate-type={kind}',
                         '-Clink-arg=-Wl,-x', 'main.rs'], folder)
        told = (folder / 'arguments').read_text()
        for part in ('-m64', '-Wl,--dynamicbase', '-Wl,--high-entropy-va', '-Wl,--nxcompat',
                     '-Wl,--no-insert-timestamp', '-nodefaultlibs', '-lmingwex', '-lkernel32', '-lz', '-Wl,-x', *more):
            if part not in told:
                raise Failure(f'the linker is not told {part!r}: {told}')
    compile_program([driver, f'--target={target.name}', '-lframework=Cocoa', 'main.rs'], folder, status=1,
                    message='Apple targets')


ENDING = """
extern crate proc_macro;
use proc_macro::TokenStream;
extern "C" fn no_way_out() {
    panic!("last words")
}
#[proc_macro]
pub fn panics(_: TokenStream) -> TokenStream {
    no_way_out();
    TokenStream::new()
}
#[proc_macro]
pub fn leaves(_: TokenStream) -> TokenStream {
    std::process::exit(3)
}
"""


def ending_macros(driver, target, folder):
    """What a macro said counts, although its process is gone when the compiler reads it."""
    (folder / 'ending.rs').write_text(ENDING)
    named = compile_program([driver, '--edition=2024', '--crate-type=proc-macro', '--print=file-names',
                             'ending.rs'], folder).stdout.decode().strip()
    compile_program([driver, '--edition=2024', '--crate-type=proc-macro', 'ending.rs'], folder)
    for name, message in (('panics', 'proc macro panicked: panic in a function that cannot unwind'),
                          ('leaves', 'the host exited (exit status: 3) while running a macro of `ending`')):
        (folder / 'main.rs').write_text(f'fn main() {{ ending::{name}!(); }}\n')
        for _ in range(3):
            compile_program([driver, f'--target={target.name}', '--edition=2024', f'--extern=ending={named}',
                             'main.rs'], folder, status=1, message=message)


def workspace(driver, target, source, folder):
    """Cargo builds a script and a macro for the host, and the rest of `source` for `target`."""
    shutil.copytree(source, folder / 'workspace')
    variable = f"CARGO_TARGET_{target.name.upper().replace('-', '_')}"
    env = clean_environment(RUSTC=str(driver), CARGO_HOME=str(folder / 'home'), CARGO_TERM_COLOR='never',
                            CARGO_TARGET_DIR=str(folder / 'target'))
    if target.linking:
        env[f'{variable}_RUSTFLAGS'] = ' '.join(target.linking)
    if target.runner:
        env[f'{variable}_RUNNER'] = ' '.join(target.runner)
    declared = json.loads((source / 'expected.json').read_bytes())
    for command, text in declared.items():
        verb, *rest = command.split()
        if verb == 'invoke':
            # A host calls a function of a module that has no `main`.
            module, function, *numbers = rest
            path = folder / 'target' / target.name / 'debug' / f'{module}.wasm'
            result = execute([*target.runner, '--invoke', function, path, *numbers], folder, env)
            if result.returncode:
                raise Failure(f'{command} exited {result.returncode}: {shown(result.stderr)}')
            same(command, text, result.stdout.decode())
            continue
        result = execute([Pinned().cargo, verb, '--offline', '--locked', '--quiet',
                          '--target', target.name, *rest], folder / 'workspace', env, timeout=600)
        if result.returncode:
            raise Failure(f'cargo {command} exited {result.returncode}: {shown(result.stderr)}')
        same(f'cargo {command}', text.replace('{target}', target.name), plain(result.stdout))


def cross(lesson):
    """The checks of a lesson about one target, with the earlier lessons' programs for it."""
    suite = json.loads((lesson.group / 'tests/suite.json').read_bytes())
    names = [suite['target']] if 'target' in suite else suite['targets']
    # A Mac runs the programs for its own processor.
    here = [name for name in names if name == HOST.name]
    for name in here if HOST.name.endswith('-apple-darwin') else names:
        for label, check in one_target(lesson, suite, tools(name)):
            yield label if len(names) == 1 else f"{name.split('-')[0]}: {label}", check


def without_a_system(lesson, target):
    """The checks for modules that no system and no C library serve."""
    driver = install_for(lesson.compiler, target)
    tests = lesson.group / 'tests/no-system'
    for path in sorted(tests.glob('hosted-*.json')):
        yield path.relative_to(lesson.group).as_posix(), lambda work, path=path: hosted(driver, path, work, target)
    for name in ('pair', 'given-memory'):
        yield (f'tests/no-system/spec/{name}',
               lambda work, name=name: two_modules(driver, target, tests / 'spec' / name, work))
    yield 'tests/no-system/spec/described', lambda work: described(driver, target, tests / 'spec/described', work)
    yield 'tests/no-system/spec/from-c', lambda work: c_module(driver, target, tests / 'spec/from-c', work)
    yield 'tests/no-system/workspace', lambda work: workspace(driver, target, tests / 'workspace', work)


def one_target(lesson, suite, target):
    driver = install_for(lesson.compiler, target)
    tests = lesson.group / 'tests'
    for path in sorted(tests.glob('hosted-*.json')):
        yield path.relative_to(lesson.group).as_posix(), lambda work, path=path: hosted(driver, path, work, target)
    yield 'another target', lambda work: other_target(driver, target, work)
    yield 'tests/spec/from-c', lambda work: from_c(driver, target, tests / 'spec/from-c', work)
    if target.name == 'wasm32-wasip1':
        yield 'startup code of its own', lambda work: own_startup(driver, target, work)
        yield from without_a_system(lesson, tools('wasm32-unknown-unknown'))
    if target.name.endswith('-apple-darwin'):
        yield 'arguments of the linker', lambda work: macos_link(driver, target, work)
        yield 'macros that end', lambda work: ending_macros(driver, target, work)
    if '-windows-' in target.name:
        yield 'arguments of the linker', lambda work: windows_link(driver, target, work)
    # Targets may share a workspace.
    crates = (tests / suite.get('workspace', 'workspace')).resolve()
    yield 'tests/workspace', lambda work: workspace(driver, target, crates, work)
    left_out = {name for names in suite['left_out'].values() for name in names}
    # What another lesson leaves out for its processor has no meaning on this one either.
    if other := suite.get('left_out_as_in', {}).get(target.name):
        other = json.loads((lesson.group.parent / other / 'tests/suite.json').read_bytes())
        left_out.update(name for names in other['left_out'].values() for name in names)
    outputs = suite.get('outputs', {})
    rows = json.loads((HERE / 'catalog.json').read_bytes())['lessons']
    for row in rows[:[row['feature'] for row in rows].index(suite['stage'])]:
        if row['suite'] == 'cross':
            continue
        folder = lesson.group.parent / row.get('directory', row['feature'])
        for path in sorted((folder / 'tests').glob('hosted-*.json')):
            name = f"{row['origin']}/{path.stem.removeprefix('hosted-')}"
            if name in left_out:
                left_out.remove(name)
                continue
            yield (path.relative_to(lesson.group.parent).as_posix(),
                   lambda work, path=path, name=name:
                   hosted(driver, path, work, target, outputs.get(name)))
    if left_out:
        raise Failure(f"no program has the name {', '.join(sorted(left_out))}")
