"""Compile COBOL calls and compare their results with fixtures and the C ABI."""

import ctypes as ct
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
HEADER = (ROOT / 'capi/include/ricemath_spectral_core.h').read_text()
PROTOTYPES = re.findall(r'(int32_t|size_t) rm_spectralcore_(\w+)\(([^;]+)\);', HEADER)
NAMES = {name for _, name, _ in PROTOTYPES}
COVERAGE = (ROOT / 'docs/language-coverage.md').read_text().splitlines()
for _, name, _ in PROTOTYPES:
    if name.endswith(('_ratio', '_i64')):
        plain, form = name.rsplit('_', 1)
        assert plain in NAMES, f'No plain C function for {name}'
        reason = f'| cobol | `*_{form}` | the forms of this language come with its own task |'
        assert reason in COVERAGE, f'No documented COBOL reason for {name}'
PROTOTYPES = [p for p in PROTOTYPES if not p[1].endswith(('_ratio', '_i64'))]
if '--coverage-only' in sys.argv:
    print(f'COBOL coverage: {len(PROTOTYPES)} native exports; number forms have documented reasons')
    sys.exit(0)
LIB = ct.CDLL(str(ROOT / 'target/release/libricemath_spectral_core_capi.so'))
# A conda gcc on PATH cannot see libcob.h; the system gcc can.
if 'COB_CC' not in os.environ and Path('/usr/bin/gcc').exists():
    os.environ['COB_CC'] = '/usr/bin/gcc'
BUILD = ROOT / 'target/cobol'
BUILD.mkdir(parents=True, exist_ok=True)


def params(text):
    return [tuple(p.strip().rsplit(' ', 1)) for p in text.split(',')]


def num(value):
    return format(float(value), '.17E')


def scalar_type(base):
    """Return the ctypes type and COBOL usage for a C base type."""
    single = base in ('float', 'rm_spectralcore_c32', 'rm_spectralcore_variance32')
    ctype = ct.c_float if single else ct.c_double
    usage = 'comp-1' if single else 'comp-2'
    if base == 'size_t':
        wide = ct.sizeof(ct.c_size_t) == 8
        return ct.c_size_t, 'binary-double unsigned' if wide else 'binary-long unsigned'
    if base == 'int32_t':
        return ct.c_int32, 'binary-long signed'
    return ctype, usage


class Suite:
    """Given C inputs, when COBOL calls the ABI, then all outputs agree."""

    def __init__(self):
        self.declarations = []
        self.code = []
        self.covered = set()
        self.count = 0

    def case(self, name, values, expected=None, reject=False, scale=None):
        self.count += 1
        tag = f't{self.count}'
        result, _, signature = next(p for p in PROTOTYPES if p[1] == name)
        f = getattr(LIB, 'rm_spectralcore_' + name)
        f.restype = ct.c_size_t if result == 'size_t' else ct.c_int32
        actual = []
        arrays = {}
        buf = ct.create_string_buffer(100)
        setup = []
        f.argtypes = []
        for typ, raw in params(signature):
            arg = raw.lstrip('*')
            pointer = '*' in raw or '*' in typ
            base = typ.replace('const ', '').replace('*', '').strip()
            if base == 'rm_spectralcore_detail':
                buf = ct.create_string_buffer(100)
                actual.append(buf)
                f.argtypes.append(ct.c_void_p)
                setup.append('set rm-detail to address of detail-buffer')
                continue
            ctype, usage = scalar_type(base)
            single = ctype is ct.c_float
            dest = 'rm-' + arg.replace('_', '-')
            if arg == 'spacing' and single:
                dest += '32'
            value = values[arg]
            if pointer:
                data = list(value)
                carray = (ctype * max(1, len(data)))(*data)
                actual.append(carray)
                f.argtypes.append(ct.c_void_p)
                field = tag + '-' + arg.replace('_', '-')
                self.declarations += [f'01 {field}-buffer.', f'  02 {field} {usage} occurs {max(1, len(data))}.']
                for i, v in enumerate(data if arg != "scratch" else [], 1):
                    setup.append(f'move {num(v) if ctype in (ct.c_double, ct.c_float) else v} to {field}({i})')
                setup.append(f'set {dest} to address of {field}-buffer')
                arrays[arg] = (field, carray, ctype)
            else:
                actual.append(ctype(value))
                f.argtypes.append(ctype)
                setup.append(f'move {num(value) if ctype in (ct.c_double, ct.c_float) else value} to {dest}')
        status = f(*actual)
        assert (status != 0) if reject else (status == 0 or result == 'size_t'), (name, status, values["x_len"], values["out_len"], bytes(buf))
        self.code += [f'*> Case {self.count}: {name}', *setup, f'perform rm-{name.replace("_", "-")}',
                      f'if rm-{"size-result" if result == "size_t" else "status"} not = {status}',
                      f' display "FAIL {name}: status " rm-status', ' move 1 to return-code', ' goback', 'end-if']
        if result == 'int32_t':
            self.code += [f'if detail-kind not = {status}', ' display "FAIL detail kind"',
                          ' move 1 to return-code', ' goback', 'end-if']
            if reject:
                self.code += ['if detail-reason(1:1) = low-value', ' display "FAIL empty error"',
                              ' move 1 to return-code', ' goback', 'end-if']
        self.expect(name, arrays, expected, scale)
        self.covered.add(name)

    def expect(self, name, arrays, expected, scale):
        """Emit COBOL comparisons of output arrays with the wanted values."""
        for arg in ('out', 'variance', 'out_std_dev', 'x'):
            if arg not in arrays or (arg == 'x' and 'shift' not in name):
                continue
            field, data, ctype = arrays[arg]
            want = (expected.get(arg, list(data)) if isinstance(expected, dict)
                    else expected if expected is not None and arg == 'out' else list(data))
            for i, v in enumerate(want, 1):
                limit = (3e-5 if ctype == ct.c_float else 2e-12) * max(1, abs(v))
                if scale is not None:
                    # The same generated scale and family factors as the Rust replays.
                    factor = {'dft_direct': 8, 'fft': 16, 'dft_direct_u': 16, 'fft_u': 32,
                              'rfft': 16, 'real_transform': 48, 'fftn': 16,
                              'transform_axes': 16, 'fftfreq': 4, 'rfftfreq': 4,
                              'next_fast_len': 0}[name.removesuffix('_f32')]
                    eps = 2.0 ** (-23 if ctype == ct.c_float else -52)
                    limit = factor * eps * scale
                self.code += [f'if function abs({field}({i}) - {num(v)}) > {num(limit)}',
                              f' display "FAIL {name} {arg}({i})"',
                              ' move 1 to return-code', ' goback', 'end-if']

    def run(self):
        missing = {p[1] for p in PROTOTYPES if not p[1].startswith('polar')} - self.covered
        assert not missing, missing
        source = ['identification division.', 'program-id. checks.', 'environment division.',
                  'configuration section.', 'repository. function all intrinsic.',
                  'data division.', 'working-storage section.',
                  'copy "rm-constants.cpy".', 'copy "rm-arguments.cpy".',
                  *[f'copy "rm-{t}.cpy".' for t in ('c64', 'c32', 'variance64', 'variance32', 'polar64', 'polar32')],
                  'copy "rm-detail.cpy" replacing ==rm-detail== by ==detail-buffer==',
                  ' ==rm-kind== by ==detail-kind== ==rm-argument== by ==detail-argument==',
                  ' ==rm-reason== by ==detail-reason==.', '01 measured-size binary-long.',
                  *self.declarations, 'procedure division.',
                  'move length of detail-buffer to measured-size', 'if measured-size not = 100', ' move 1 to return-code', ' goback', 'end-if',
                  *[line for name, size in (('c64', 16), ('c32', 8), ('variance64', 24), ('variance32', 12), ('polar64', 32), ('polar32', 16))
                    for line in (f'move length of rm-{name} to measured-size', f'if measured-size not = {size}', ' move 1 to return-code', ' goback', 'end-if')],
                  *self.code,
                  f'display "COBOL PASS: {self.count} cases, {len(self.covered)} exports"',
                  'move 0 to return-code', 'goback.', 'copy "rm-calls.cpy".']
        path = BUILD / 'checks.cob'
        path.write_text('\n'.join(source) + '\n')
        subprocess.run(['cobc', '-x', '-free', '-Wall', '-Werror', '-fstatic-call',
                        '-fno-gen-c-decl-static-call', '-A', '-include ' + str(ROOT / 'cobol/include/rm-calls.h'),
                        '-I', str(ROOT / 'cobol/copy'), str(path),
                        str(ROOT / 'target/release/libricemath_spectral_core_capi.a'),
                        '-ldl', '-lpthread', '-lm', '-o', str(BUILD / 'checks')], check=True)
        subprocess.run([str(BUILD / 'checks')], check=True)


def defaults(name):
    """Small nontrivial arrays cover each pointer, scalar, and precision."""
    n = 4
    v: dict[str, Any] = {'x': [1., 0., 2., 0., 3., 0., 4., 0.], 'x_len': n,
             'std_dev': [.5, .25], 'std_dev_len': 1, 'direction': 0, 'norm': 0,
             'out': [0.] * 8, 'out_len': n, 'variance': [0.] * 12, 'variance_len': n,
             'out_std_dev': [0.] * 4, 'out_std_dev_len': n,
             'scratch': [0.] * 256, 'scratch_len': 128,
             'shape': [2, 2], 'ndim': 2, 'axes': [0, 1], 'axes_len': 2,
             'kinds': [1, 6], 'kinds_len': 2, 'offsets': [0, 1, 4], 'offsets_len': 3,
             'n': n, 'kind': 1, 'spacing': .5}
    for prefixes, extra in OVERRIDES:
        if name.startswith(prefixes) and not name.startswith(EXCLUDE.get(prefixes, ())):
            v.update(extra)
    if name == 'next_fast_len':
        v.update(n=17, out=[0])
    return v


_REAL = [1., 2., 3., 4.]
_SPECTRAL = {'x': _REAL, 'std_dev': [.5], 'out': [0.] * 4, 'order': 0, 'window': [1.] * 4, 'window_len': 4}
# Ordered overrides: later entries win, as the earlier if-chain did.
OVERRIDES = [
    (('real_transform', 'inverse_real_transform', 'rfft'), {'x': _REAL, 'std_dev': [.5]}),
    (('real_transform', 'inverse_real_transform', 'irfft', 'fftfreq', 'rfftfreq'), {'out': [0.] * 4}),
    (('rfft',), {'out': [0.] * 6, 'out_len': 3, 'variance': [0.] * 9, 'variance_len': 3}),
    (('rfftfreq',), {'out': [0.] * 3, 'out_len': 3}),
    (('irfft',), {'x': [10., 0., -2., 2., -2., 0.], 'x_len': 3}),
    (('rfftn',), {'x': _REAL, 'std_dev': [.5], 'out': [0.] * 8, 'out_len': 4, 'variance': [0.] * 12, 'variance_len': 4}),
    (('irfftn',), {'x': [10., 0., -2., 0., -4., 0., 0., 0.], 'x_len': 4, 'out': [0.] * 4, 'out_len': 4}),
    (('hartley', 'inverse_hartley', 'walsh_hadamard', 'inverse_walsh_hadamard', 'mdct', 'imdct'), _SPECTRAL),
    (('mdct',), {'out': [0.] * 2, 'out_len': 2}),
    (('imdct',), {'x': [1., 2.], 'x_len': 2}),
]
# 'rfft' override must not apply to rfftfreq (the original excluded it).
EXCLUDE = {('rfft',): ('rfftfreq',)}


suite = Suite()
for _, name, _ in PROTOTYPES:
    if name.startswith('polar'):
        continue
    suite.case(name, defaults(name))
    if not name.endswith('scratch_len'):
        bad = defaults(name)
        if 'freq' in name:
            bad['spacing'] = 0
        elif name == 'next_fast_len':
            bad['n'] = 0
        elif 'shift' in name:
            bad['axes'] = [0, 0]
        elif name.startswith('transform_axes'):
            bad['kinds'] = [99, 99]
        else:
            bad['x_len'] = 0
        suite.case(name, bad, reject=True)
        if '_u' in name:
            bad_sd = defaults(name)
            bad_sd['std_dev'] = [-.5, -.25]
            suite.case(name, bad_sd, reject=True)

# Replay all plain transform and frequency fixtures in both precisions.
for line in (ROOT / 'tests/fixtures/values.tsv').read_text().splitlines()[2:]:
    family, args, error, result, _scale = line.split('\t')
    if not error and family == 'dft_u':
        a = args.split(';')
        sd = [float(t) for t in a[1].split(',')]
        n = len(sd) // 2
        v = defaults('fft_u')
        v.update(x=[1., 0.] * n, x_len=n, std_dev=sd, std_dev_len=n,
                 direction=int(a[0] == 'inverse'), norm=2 if a[0] == 'inverse' else 0,
                 out=[0.] * (2 * n), out_len=n, variance=[0.] * (3 * n), variance_len=n,
                 scratch=[0.] * (128 * n), scratch_len=64 * n)
        want = {'variance': [float(t) for t in result.split(',')]}
        for fn in ('dft_direct_u', 'fft_u'):
            for suffix in ('', '_f32'):
                suite.case(fn + suffix, v, expected=want, scale=float(_scale))
        continue
    if error or family not in ('dft', 'rfft', 'real_transform', 'fftn', 'mixed', 'fftfreq', 'rfftfreq', 'next_fast_len'):
        continue
    a = args.split(';')
    want = [float(v) for v in result.split(',')]
    name = {'dft': 'dft_direct', 'mixed': 'transform_axes'}.get(family, family)
    v = defaults(name)
    if family == 'dft':
        v.update(x=[float(t) for t in a[2].split(',')], direction=int(a[0] == 'inverse'),
                 norm=['backward', 'ortho', 'forward'].index(a[1]))
    elif family == 'rfft':
        v['x'] = [float(t) for t in a[0].split(',')]
    elif family == 'real_transform':
        v.update(x=[float(t) for t in a[1].split(',')],
                 kind=['dct1', 'dct2', 'dct3', 'dct4', 'dst1', 'dst2', 'dst3', 'dst4'].index(a[0]))
    elif family in ('fftn', 'mixed'):
        v.update(x=[float(t) for t in a[2].split(',')], shape=[int(t) for t in a[0].split(',')])
        v['ndim'] = len(v['shape'])
        if family == 'fftn':
            v['axes'] = [int(t) for t in a[1].split(',')]
            v['axes_len'] = len(v['axes'])
        else:
            v['kinds'] = [['none', 'fft', 'ifft', 'dct1', 'dct2', 'dct3', 'dct4', 'dst1', 'dst2', 'dst3', 'dst4'].index(t) for t in a[1].split(',')]
            v['kinds_len'] = len(v['kinds'])
    elif family in ('fftfreq', 'rfftfreq'):
        v.update(n=int(a[0]), spacing=float(a[1]))
    else:
        v['n'] = int(a[0])
    if family in ('dft', 'fftn', 'mixed'):
        v['x_len'] = len(v['x']) // 2
    elif family in ('rfft', 'real_transform'):
        v['x_len'] = len(v['x'])
    v['scratch_len'] = max(128, 64 * v['x_len'])
    v['scratch'] = [0.] * (2 * v['scratch_len'])
    v['out'] = [0] * len(want)
    v['out_len'] = len(want) // 2 if family in ('dft', 'rfft', 'fftn', 'mixed') else len(want)
    for suffix in ('', '_f32') if family != 'next_fast_len' else ('',):
        suite.case(name + suffix, v, expected=want, scale=float(_scale or 1))
        if family == 'dft':
            suite.case('fft' + suffix, v, expected=want, scale=float(_scale))
suite.run()
