"""What GDB shows at places of a program. GDB runs this file itself (`gdb -x`).

`SESSION` names a JSON file with the places in the order in which the program comes to them, and
`SEEN` the file for what is there.
"""
import json
import os
from pathlib import Path
import re

import gdb

ADDRESS = re.compile(r'0x[0-9a-f]+(?: <[^>]*>)?')
# A caller of these is the library's, which has no debug information with every compiler.
OUTER = re.compile(r'::main$')


def text(value):
    """The value as GDB prints it, with no address."""
    return ADDRESS.sub('ADDRESS', value.format_string(raw=True))


def variables(frame):
    """Each variable that the code at hand can name, with the block of the one that hides others."""
    found, block = {}, frame.block()
    while block and not block.is_global and not block.is_static:
        for symbol in block:
            if symbol.is_variable or symbol.is_argument:
                found.setdefault(symbol.name, text(frame.read_var(symbol, block)))
        if block.function:
            break
        block = block.superblock
    return found


def callers(frame):
    names = []
    while frame and frame.name() and not (names and OUTER.search(names[-1])):
        names.append(frame.name())
        frame = frame.older()
    return names


def look(stop):
    """Runs the program up to `stop`, or takes one step there, and tells what is there."""
    if stop.get('step'):
        gdb.execute('step', to_string=True)
    else:
        if gdb.Breakpoint(stop['place'], temporary=True).pending:
            return {'error': f"GDB knows no place {stop['place']}"}
        gdb.execute('continue' if gdb.selected_inferior().pid else 'run', to_string=True)
    if not gdb.selected_inferior().pid:
        return {'error': f"the program never came to {stop['place']}"}
    frame = gdb.selected_frame()
    place = frame.find_sal()
    found = {'line': place.line, 'file': place.symtab and place.symtab.fullname(),
             'callers': callers(frame), 'from': frame.older() and frame.older().find_sal().line,
             'variables': variables(frame), 'values': {}, 'types': {}}
    for kind, show in (('values', text), ('types', lambda value: str(value.type))):
        for expression in stop.get(kind, ()):
            try:
                found[kind][expression] = show(gdb.parse_and_eval(expression))
            except gdb.error as error:
                found[kind][expression] = f'error: {error}'
    return found


for option in ('confirm off', 'pagination off', 'debuginfod enabled off', 'startup-with-shell off',
               'breakpoint pending on', 'print elements 50', 'width 0', 'language auto'):
    gdb.execute(f'set {option}')
seen = []
for each in json.loads(Path(os.environ['SESSION']).read_text()):
    try:
        seen.append(look(each))
    except gdb.error as error:
        seen.append({'error': str(error)})
    if 'error' in seen[-1]:
        break
Path(os.environ['SEEN']).write_text(json.dumps(seen))
gdb.execute('kill')
