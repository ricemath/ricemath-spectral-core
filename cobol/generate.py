"""Write COBOL copybooks from the repository C header. Use --check to check them."""

import ctypes
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADER = (ROOT / 'capi/include/ricemath_spectral_core.h').read_text()
BOOKS = ROOT / 'cobol/copy'
BANNER = '*> From capi/include/ricemath_spectral_core.h. See cobol/generate.py.\n'
size_usage = 'binary-double unsigned' if ctypes.sizeof(ctypes.c_size_t) == 8 else 'binary-long unsigned'
files = {}
constants = [f'78 rm-{name.lower().replace("_", "-")} value {value}.'
             for name, value in re.findall(r'^#define RM_SPECTRALCORE_(\w+) (\d+)$', HEADER, re.MULTILINE)]
files['rm-constants.cpy'] = constants
arguments = {'status': 'binary-long signed', 'size-result': size_usage}
calls = []
casts = ["/* C declarations and pointer casts for GnuCOBOL generated calls. */",
         '#ifndef RM_COBOL_CALLS_H', '#define RM_COBOL_CALLS_H',
         '#include "../../capi/include/ricemath_spectral_core.h"']
for result, name, signature in re.findall(r'(int32_t|size_t) rm_spectralcore_(\w+)\(([^;]+)\);', HEADER):
    if name.endswith(('_ratio', '_i64')):
        continue  # The number forms of this language have their own task.
    if name.startswith('polar'):
        continue  # GnuCOBOL cannot pass a C aggregate by value.
    pieces = [part.strip().rsplit(' ', 1) for part in signature.split(',')]
    names = [arg.lstrip('*') for _, arg in pieces]
    cast_args = [f'({typ} *)({arg.lstrip(chr(42))})' if arg.startswith('*') else arg for typ, arg in pieces]
    casts.append(f'#define rm_spectralcore_{name}({", ".join(names)}) rm_spectralcore_{name}({", ".join(cast_args)})')
    calls += [f'rm-{name.replace("_", "-")}.', f'    call static "rm_spectralcore_{name}" using']
    for part in signature.split(','):
        typ, arg = part.strip().rsplit(' ', 1)
        pointer = '*' in arg or '*' in typ
        field = arg.lstrip('*').replace('_', '-')
        if typ == 'float' and not pointer:
            field += '32'
        usage = 'pointer' if pointer else {'size_t': size_usage, 'int32_t': 'binary-long signed', 'double': 'comp-2', 'float': 'comp-1'}[typ]
        arguments[field] = usage
        calls.append(f'        by value rm-{field}')
    calls += [f'        returning rm-{"size-result" if result == "size_t" else "status"}', '    end-call.']
files['rm-arguments.cpy'] = ['*> Pointer fields must address caller-owned buffers.', f'*> size_t has {ctypes.sizeof(ctypes.c_size_t)} bytes on this target.'] + [f'01 rm-{name} usage {usage}.' for name, usage in arguments.items()]
files['rm-calls.cpy'] = calls
for name, body in re.findall(r'typedef struct rm_spectralcore_(\w+) \{([^}]+)\}', HEADER):
    lines = [f'01 rm-{name}.']
    for typ, field, length in re.findall(r'(int32_t|double|float|char) (\w+)(?:\[(\d+)\])?;', body):
        usage = {'int32_t': 'binary-long signed', 'double': 'comp-2', 'float': 'comp-1', 'char': f'pic x({length})'}[typ]
        lines.append(f'    02 rm-{field.replace("_", "-")} {usage}.')
    files[f'rm-{name}.cpy'] = lines
for name, lines in files.items():
    text = BANNER + '\n'.join(lines) + '\n'
    path = BOOKS / name
    if '--check' in sys.argv:
        if not path.is_file() or path.read_text() != text:
            raise SystemExit(f'COBOL copybook differs: {path.relative_to(ROOT)}')
    else:
        path.write_text(text)
print('COBOL copybooks match the C header')

cast_path = ROOT / 'cobol/include/rm-calls.h'
cast_text = '\n'.join(casts) + '\n#endif\n'
if '--check' in sys.argv:
    if not cast_path.is_file() or cast_path.read_text() != cast_text:
        raise SystemExit('COBOL C call declarations differ')
else:
    cast_path.parent.mkdir(parents=True, exist_ok=True)
    cast_path.write_text(cast_text)
