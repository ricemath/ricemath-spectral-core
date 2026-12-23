"""Write the MEX gateway table and the MATLAB wrappers from the C header.

Standard library only. Run from anywhere:
  python3 -I tools/matlab/gen_mex.py            write matlab/generated/
  python3 -I tools/matlab/gen_mex.py --check    fail with a diff when a file is stale
  python3 -I tools/matlab/gen_mex.py --list     print the bound functions
  python3 -I tools/matlab/gen_mex.py --list-skipped
"""

import difflib
import re
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_spectral_core.h"
OUT = ROOT / "matlab" / "generated"
PREFIX = "rm_spectralcore_"
MAX_SLOTS = 16

# One-line text for each bound function: (H1 line, {argument: description}, {output: description}).
DOCS = {
    "polar": (
        "Amplitude and phase of a complex value, with their standard deviations.",
        {
            "value": "complex value (any unit)",
            "variance": "struct with fields re, im, covariance: the variances of the real and "
            "imaginary part and their covariance (unit squared)",
        },
        {
            "amplitude": "amplitude (unit of value)",
            "amplitude_std_dev": "standard deviation of the amplitude (unit of value)",
            "phase": "phase (radian)",
            "phase_std_dev": "standard deviation of the phase (radian)",
        },
    ),
    "fft_scratch_len": (
        "Number of complex scratch items that fft needs for a length.",
        {"n": "transform length (count)"},
        {"value": "number of scratch items (count)"},
    ),
    "real_scratch_len": (
        "Number of complex scratch items that a real transform needs.",
        {
            "n": "transform length (count)",
            "kind": "kind code 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8, DST 5 to 8",
        },
        {"value": "number of scratch items (count)"},
    ),
    "next_fast_len": (
        "Smallest length not below n that the library transforms fast.",
        {"n": "length (count)"},
        {"value": "the length (count)"},
    ),
}


def parse_structs(text: str) -> dict[str, list[str]]:
    """Return {typedef name: [field names]}."""
    out = {}
    for m in re.finditer(r"typedef struct (\w+) \{(.*?)\} (\w+);", text, re.DOTALL):
        fields = re.findall(r"\b(?:double|float|int32_t)\s+(\w+)(?:\[\d+\])?;", m.group(2))
        out[m.group(3)] = fields
    return out


def parse_functions(text: str) -> list[tuple[str, str, list[tuple[str, str]]]]:
    """Return a list of (return type, name, [(type, name)])."""
    funcs = []
    for m in re.finditer(r"^(int32_t|size_t) (rm_spectralcore_\w+)\((.*)\);$", text, re.MULTILINE):
        args = []
        for part in m.group(3).split(","):
            mm = re.match(r"(.*?)(\w+)$", part.strip())
            if mm is None:
                raise SystemExit("cannot parse argument: " + part)
            args.append((mm.group(1).strip(), mm.group(2)))
        funcs.append((m.group(1), m.group(2)[len(PREFIX) :], args))
    return funcs


def classify(ret: str, args: list, structs: dict) -> dict | str:
    """Return a bound description, or a string with the reason to skip."""
    ins, result = [], None
    for typ, name in args:
        if name == "detail":
            continue
        if "*" in typ:
            if name == "out" and not typ.startswith("const"):
                base = typ.replace("*", "").strip()
                if base in structs or base == "size_t":
                    result = base
                    continue
            return "pointer argument " + name
        if typ in structs:
            ins.append((name, typ, structs[typ]))
        elif typ in ("double", "float", "size_t", "int32_t"):
            ins.append((name, typ, None))
        else:
            return "type " + typ
    if ret == "size_t":
        result = "size_t"
    return {"ins": ins, "result": result}


BUFFERS: dict = {}

# Slice element letter of a C type: C complex (two doubles), R real, Z size_t, I int32, V variance.
SLICE_KIND = {
    "rm_spectralcore_c64": "C",
    "double": "R",
    "size_t": "Z",
    "int32_t": "I",
    "rm_spectralcore_variance64": "V",
}
SCALAR_KIND = {"double": "d", "size_t": "z", "int32_t": "i"}
# Number of doubles for one item of each slice kind.
WIDTH = {"C": 2, "R": 1, "Z": 1, "I": 1, "V": 3}
# Length rule of the caller buffers (C expression): the length rule of docs/c-api.md.
OUT_LEN = {
    "rfft": "x_len / 2 + 1",
    "rfft_u": "x_len / 2 + 1",
    "irfft": "out_len",
    "irfft_u": "out_len",
    "mdct": "x_len / 2",
    "imdct": "x_len * 2",
    "fftfreq": "out_len",
    "rfftfreq": "n / 2 + 1",
    "rfftn": "rm_shape_len(shape, ndim, axes, axes_len, 1)",
    "rfftn_u": "rm_shape_len(shape, ndim, axes, axes_len, 1)",
    "irfftn": "rm_shape_len(shape, ndim, axes, axes_len, 0)",
    "irfftn_u": "rm_shape_len(shape, ndim, axes, axes_len, 0)",
}
# Functions where the length of the output is an argument of the wrapper.
OUT_LEN_ARG = {"irfft", "irfft_u", "fftfreq"}
# Scratch length rule (C expression, number of complex items).
SCRATCH = {
    "fft": "rm_spectralcore_fft_scratch_len(x_len)",
    "fft_u": "rm_spectralcore_fft_scratch_len(x_len)",
    "rfft": "rm_spectralcore_fft_scratch_len(x_len)",
    "rfft_u": "rm_spectralcore_fft_scratch_len(x_len)",
    "irfft": "rm_spectralcore_fft_scratch_len(out_len)",
    "irfft_u": "rm_spectralcore_fft_scratch_len(out_len)",
    "real_transform": "rm_spectralcore_real_scratch_len(x_len, kind)",
    "inverse_real_transform": "rm_spectralcore_real_scratch_len(x_len, kind)",
    "real_transform_u": "rm_spectralcore_real_scratch_len(x_len, kind)",
    "fftn": "rm_spectralcore_fftn_scratch_len(shape, ndim, axes, axes_len)",
    "fftn_u": "rm_spectralcore_fftn_scratch_len(shape, ndim, axes, axes_len)",
    "rfftn": "rm_spectralcore_rfftn_scratch_len(shape, ndim, axes, axes_len)",
    "rfftn_u": "rm_spectralcore_rfftn_scratch_len(shape, ndim, axes, axes_len)",
    "irfftn": "rm_spectralcore_irfftn_scratch_len(shape, ndim, axes, axes_len)",
    "irfftn_u": "rm_spectralcore_irfftn_scratch_len(shape, ndim, axes, axes_len)",
    "transform_axes": "rm_spectralcore_transform_axes_scratch_len(shape, ndim, kinds, kinds_len)",
    "transform_axes_u": "rm_spectralcore_transform_axes_scratch_len(shape, ndim, kinds, kinds_len)",
    "fft_batch": "rm_spectralcore_fft_batch_scratch_len(offsets, offsets_len)",
    "fft_batch_u": "rm_spectralcore_fft_batch_scratch_len(offsets, offsets_len)",
}


def parse_items(args: list) -> list | str:
    """Return the items (slices and scalars) of an argument list, or the reason to skip."""
    items = []
    i = 0
    while i < len(args):
        typ, aname = args[i]
        i += 1
        if aname == "detail":
            continue
        if "*" not in typ:
            if typ not in SCALAR_KIND:
                return "type " + typ
            items.append({"role": "scalar", "name": aname, "kind": SCALAR_KIND[typ]})
            continue
        base = typ.replace("const", "").replace("*", "").strip()
        nxt = args[i] if i < len(args) else ("", "")
        is_len = nxt[1] == aname + "_len" or (aname == "shape" and nxt[1] == "ndim")
        if base not in SLICE_KIND or nxt[0] != "size_t" or not is_len:
            return "pointer argument " + aname
        role = "in" if typ.startswith("const") else "buf"
        items.append({"role": role, "name": aname, "len": nxt[1], "kind": SLICE_KIND[base]})
        i += 1
    return items


def buffer_info(name: str, ret: str, args: list) -> dict | str:
    """Describe a function with slice arguments, or return a string with the reason to skip."""
    items = parse_items(args)
    if isinstance(items, str):
        return items
    ins = []
    outs = []
    for it in items:
        if it["role"] in ("scalar", "in"):
            ins.append(it)
        elif it["name"] == "x":
            it["inplace"] = True
            ins.append(it)
            outs.append(it)
        elif it["name"] != "scratch":
            outs.append(it)
            if it["name"] == "out" and name in OUT_LEN_ARG:
                ins.append({"role": "scalar", "name": "out_len", "kind": "z", "synthetic": True})
    if ret == "size_t":
        outs = [{"name": "value", "kind": "N"}]
    return {"items": items, "ins": ins, "outs": outs, "ret": ret}


def collect(text: str) -> tuple[dict, list, dict]:
    """Parse the header into the bound functions, the skipped ones and the structs."""
    structs = parse_structs(text)
    funcs = parse_functions(text)
    names = {f[1] for f in funcs}
    bound, skipped = {}, []
    buffers: dict = {}
    for ret, name, args in funcs:
        if name.endswith("_f32"):
            continue
        info = classify(ret, args, structs)
        if isinstance(info, str):
            binfo = buffer_info(name, ret, args)
            if isinstance(binfo, str):
                skipped.append((name, binfo))
            else:
                buffers[name] = binfo
            continue
        info["f32"] = (name + "_f32") in names
        info["ret"] = ret
        info["args"] = args
        info["structs"] = structs
        bound[name] = info
    BUFFERS.clear()
    BUFFERS.update(buffers)
    return bound, skipped, structs


def slots_of(info: dict) -> list[tuple[str, str]]:
    """Return a list of (slot name, kind) with kind d (float), z (size_t), i (int32)."""
    slots = []
    for name, typ, fields in info["ins"]:
        if fields:
            slots += [(name + "." + f, "d") for f in fields]
        else:
            slots.append((name, {"size_t": "z", "int32_t": "i"}.get(typ, "d")))
    return slots


def spec_of(info: dict) -> str:
    """Return the argument kinds: r real, c complex, v struct of reals."""
    out = ""
    for _name, _typ, fields in info["ins"]:
        out += "r" if not fields else ("c" if fields == ["re", "im"] else "v")
    return out


def out_names(info: dict, structs: dict, *, f32: bool) -> list[str]:
    """Return the names of the result fields."""
    if info["result"] in (None, "size_t"):
        return ["value"]
    base = info["result"]
    return structs[base.replace("64", "32") if f32 else base]


def cast(typ: str, expr: str) -> str:
    """Return the expression with a cast, except where no cast is needed."""
    return f"({typ}){expr}" if typ and typ != "double" else expr


def adapter(name: str, info: dict, structs: dict, *, f32: bool) -> str:
    """Return the C adapter that calls one export with a flat argument array."""
    sfx = "_f32" if f32 else ""
    scal = "float" if f32 else "double"
    wid = "32" if f32 else "64"
    lines = [
        (
            f"static int32_t rm_call_{name}{sfx}(const double *a, double *r, "
            "rm_spectralcore_detail *d)"
        ),
        "{",
    ]
    call, pos = [], 0
    for k, (_pname, typ, fields) in enumerate(info["ins"]):
        if fields:
            vals = ", ".join(cast(scal, f"a[{pos + j}]") for j in range(len(fields)))
            tname = typ.replace("64", wid) if f32 else typ
            lines.append(f"    const {tname} p{k} = {{{vals}}};")
            pos += len(fields)
            call.append(f"p{k}")
        else:
            call.append(
                cast(
                    {"size_t": "size_t", "int32_t": "int32_t"}.get(typ, scal),
                    f"a[{pos}]",
                )
            )
            pos += 1
    res = info["result"]
    fn = PREFIX + name + sfx
    if info["ret"] == "size_t":
        lines.extend(
            (
                "    r[0] = (double){}({});".format(fn, ", ".join(call)),
                "    (void)d;",
                "    return RM_SPECTRALCORE_OK;",
            )
        )
    elif res == "size_t":
        lines.extend(
            (
                "    size_t o = 0;",
                "    const int32_t st = {}({}, &o, d);".format(fn, ", ".join(call)),
                "    r[0] = (double)o;",
                "    return st;",
            )
        )
    else:
        tname = res.replace("64", wid) if f32 else res
        fields = structs[tname]
        lines.extend(
            (
                f"    {tname} o = {{0}};",
                "    const int32_t st = {}({}, &o, d);".format(fn, ", ".join(call)),
            )
        )
        for j, f in enumerate(fields):
            pre = "(double)o." if f32 else "o."
            lines.append(f"    r[{j}] = {pre}{f};")
        lines.append("    return st;")
    lines.append("}")
    return "\n".join(lines)


CTYPE = {"d": "double", "z": "size_t", "i": "int32_t"}
PTYPE = {
    "C": "rm_spectralcore_c64",
    "R": "double",
    "Z": "size_t",
    "I": "int32_t",
    "V": "rm_spectralcore_variance64",
}

BUF_PREAMBLE = """typedef struct rm_arg {
    const double *p;
    size_t n;
} rm_arg;

typedef struct rm_buf {
    double *p;
    size_t n;
} rm_buf;

typedef struct rm_buf_entry {
    const char *name;
    int32_t nin;
    int32_t nout;
    const char *in_kinds;
    const char *const *in_names;
    const char *const *out_names;
    int32_t (*fn)(const rm_arg *, rm_buf *, rm_spectralcore_detail *);
} rm_buf_entry;

static double *rm_alloc(size_t count, size_t width, const char *argument)
{
    if (count > (size_t)1073741824 / width) {
        rm_fail("overflow", argument, "buffer is too large");
    }
    return (double *)mxCalloc((count * width) + 1, sizeof(double));
}

static size_t rm_complex_len(const rm_arg *arg, const char *argument)
{
    if (arg->n % 2 != 0) {
        rm_fail("invalid_input", argument, "complex data needs two values for each item");
    }
    return arg->n / 2;
}

static double rm_scalar_d(const rm_arg *arg, const char *argument)
{
    if (arg->n != 1) {
        rm_fail("invalid_input", argument, "must be a scalar");
    }
    return arg->p[0];
}

static size_t rm_whole(double value, const char *argument)
{
    if (!(value >= 0.0 && value < RM_MEX_MAX_INT) || floor(value) != value) {
        rm_fail("invalid_input", argument, "not a whole number in the range of the argument");
    }
    return (size_t)value;
}

static size_t rm_scalar_z(const rm_arg *arg, const char *argument)
{
    return rm_whole(rm_scalar_d(arg, argument), argument);
}

/* Items of the result of rfftn (half = 1) or of irfftn (half = 0).
   It is 0 when the arguments are wrong. */
static size_t rm_shape_len(const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len,
                           int half)
{
    size_t total = 1;
    for (size_t i = 0; i < ndim; i++) {
        size_t dim = shape[i];
        if (half != 0 && axes_len > 0 && axes[axes_len - 1] == i) {
            dim = dim / 2 + 1;
        }
        if (dim != 0 && total > (size_t)RM_MEX_MAX_INT / dim) {
            return 0;
        }
        total *= dim;
    }
    return total;
}

static int32_t rm_to_i32(double value, const char *argument)
{
    if (!(value >= -2147483648.0 && value < 2147483648.0) || floor(value) != value) {
        rm_fail("invalid_input", argument, "not a whole number in the range of the argument");
    }
    return (int32_t)value;
}

static int32_t rm_scalar_i(const rm_arg *arg, const char *argument)
{
    return rm_to_i32(rm_scalar_d(arg, argument), argument);
}

static const size_t *rm_sizes(const rm_arg *arg, const char *argument)
{
    size_t *list = (size_t *)mxCalloc(arg->n + 1, sizeof(size_t));
    for (size_t i = 0; i < arg->n; i++) {
        list[i] = rm_whole(arg->p[i], argument);
    }
    return list;
}

static const int32_t *rm_ints(const rm_arg *arg, const char *argument)
{
    int32_t *list = (int32_t *)mxCalloc(arg->n + 1, sizeof(int32_t));
    for (size_t i = 0; i < arg->n; i++) {
        list[i] = rm_to_i32(arg->p[i], argument);
    }
    return list;
}
"""


def _input_lines(info: dict) -> list[str]:
    """Return the C lines that read the arguments of one adapter."""
    lines = []
    for k, it in enumerate(info["ins"]):
        nm = it["name"]
        if it["role"] == "scalar":
            lines.append(
                f'    const {CTYPE[it["kind"]]} {nm} = rm_scalar_{it["kind"]}(&a[{k}], "{nm}");'
            )
            continue
        kind, ln = it["kind"], it["len"]
        if kind == "C":
            lines.append(f'    const size_t {ln} = rm_complex_len(&a[{k}], "{nm}");')
            if not it.get("inplace"):
                lines.append(
                    f"    const rm_spectralcore_c64 *{nm} = (const rm_spectralcore_c64 *)a[{k}].p;"
                )
            continue
        lines.append(f"    const size_t {ln} = a[{k}].n;")
        if kind == "R":
            lines.append(f"    const double *{nm} = a[{k}].p;")
        elif kind == "Z":
            lines.append(f'    const size_t *{nm} = rm_sizes(&a[{k}], "{nm}");')
        else:
            lines.append(f'    const int32_t *{nm} = rm_ints(&a[{k}], "{nm}");')
    return lines


def _output_lines(name: str, it: dict, j: int) -> tuple[list[str], list[str]]:
    """Return the C lines and call arguments of one output item."""
    nm = it["name"]
    if it.get("inplace"):
        lines = [
            f"    o[{j}].n = x_len * 2;",
            f'    o[{j}].p = rm_alloc(x_len, 2, "x");',
            f"    (void)memcpy(o[{j}].p, a[0].p, x_len * 2 * sizeof(double));",
            f"    rm_spectralcore_c64 *const xb = (rm_spectralcore_c64 *)o[{j}].p;",
        ]
        return lines, ["xb", "x_len"]
    if nm == "scratch":
        lines = [
            f"    const size_t scratch_len = {SCRATCH[name]};",
            "    rm_spectralcore_c64 *const scratch =",
            '        (rm_spectralcore_c64 *)rm_alloc(scratch_len, 2, "scratch");',
        ]
        return lines, ["scratch", "scratch_len"]
    w = WIDTH[it["kind"]]
    lines = []
    if nm != "out":
        lines.append(f"    const size_t {it['len']} = out_len;")
    lines += [
        f"    o[{j}].n = out_len * {w};",
        f'    o[{j}].p = rm_alloc(out_len, {w}, "{nm}");',
    ]
    if it["kind"] == "R":
        lines.append(f"    double *const {nm} = o[{j}].p;")
    else:
        pt = PTYPE[it["kind"]]
        lines.append(f"    {pt} *const {nm} = ({pt} *)o[{j}].p;")
    return lines, [nm, it["len"]]


def buffer_adapter(name: str, info: dict) -> str:
    """Return the C adapter of one function with slice arguments."""
    lines = [
        f"static int32_t rm_buf_{name}(const rm_arg *a, rm_buf *o, rm_spectralcore_detail *d)",
        "{",
        *_input_lines(info),
    ]
    call = []
    if info["ret"] == "size_t":
        for it in info["items"]:
            call += [it["name"]] if it["role"] == "scalar" else [it["name"], it["len"]]
        lines += [
            '    o[0].p = rm_alloc(1, 1, "value");',
            "    o[0].n = 1;",
            "    (void)d;",
            "    o[0].p[0] = (double)rm_spectralcore_{}({});".format(name, ", ".join(call)),
            "    return RM_SPECTRALCORE_OK;",
            "}",
        ]
        return "\n".join(lines)
    if not any(i["name"] == "out_len" for i in info["ins"]):
        lines.append("    const size_t out_len = {};".format(OUT_LEN.get(name, "x_len")))
    lines.append("    (void)out_len;")
    j = 0
    for it in info["items"]:
        if it["role"] == "scalar":
            call.append(it["name"])
        elif it["role"] == "in":
            call += [it["name"], it["len"]]
        else:
            more, args = _output_lines(name, it, j)
            lines += more
            call += args
            if it.get("inplace") or it["name"] != "scratch":
                j += 1
    lines.extend(
        (
            "    return rm_spectralcore_{}({}, d);".format(name, ", ".join(call)),
            "}",
        )
    )
    return "\n".join(lines)


def make_buffer_table() -> str:
    """Return the gateway table header of the functions with slice arguments."""
    out = [
        (
            "/* Generated by tools/matlab/gen_mex.py from "
            "capi/include/ricemath_spectral_core.h. Do not edit. */"
        ),
        "#ifndef RICEMATH_SPECTRALCORE_MEX_BUFFERS_H",
        "#define RICEMATH_SPECTRALCORE_MEX_BUFFERS_H",
        "",
        BUF_PREAMBLE,
    ]
    rows = []
    for name in sorted(BUFFERS):
        info = BUFFERS[name]
        in_list = ", ".join(f'"{i["name"]}"' for i in info["ins"])
        out_list = ", ".join(f'"{i["name"]}"' for i in info["outs"])
        kinds = "".join(i["kind"] for i in info["ins"])
        out.extend(
            (
                buffer_adapter(name, info),
                f"static const char *const rm_bin_{name}[] = {{{in_list}}};",
                f"static const char *const rm_bout_{name}[] = {{{out_list}}};",
                "",
            )
        )
        rows.append(
            f'    {{"{name}", {len(info["ins"])}, {len(info["outs"])}, "{kinds}", '
            f"rm_bin_{name}, rm_bout_{name}, rm_buf_{name}}},"
        )
    out.append("static const rm_buf_entry rm_buf_table[] = {")
    out += rows
    out += [
        "};",
        "",
        "#define RM_BUF_COUNT ((int32_t)(sizeof rm_buf_table / sizeof rm_buf_table[0]))",
        "",
        "#endif",
    ]
    return "\n".join(out) + "\n"


def version() -> str:
    """Return the version of Cargo.toml."""
    for line in (ROOT / "Cargo.toml").read_text().splitlines():
        m = re.match(r'version\s*=\s*"([^"]+)"', line)
        if m:
            return m.group(1)
    message = "no version in Cargo.toml"
    raise SystemExit(message)


def entries(bound: dict) -> Iterator[tuple[str, str, bool, dict]]:
    """Yield (table name, rust name, f32 flag, info)."""
    for name in sorted(bound):
        yield name, name, False, bound[name]
        if bound[name]["f32"]:
            yield name + "_f32", name, True, bound[name]


def make_table(bound: dict, structs: dict) -> str:
    """Return the gateway table header."""
    out = [
        (
            "/* Generated by tools/matlab/gen_mex.py from "
            "capi/include/ricemath_spectral_core.h. Do not edit. */"
        ),
        "#ifndef RICEMATH_SPECTRALCORE_MEX_TABLE_H",
        "#define RICEMATH_SPECTRALCORE_MEX_TABLE_H",
        "",
        f'#define RM_MEX_VERSION "{version()}"',
        f"#define RM_MEX_MAX_SLOTS {MAX_SLOTS}",
        "",
        "typedef struct rm_mex_entry {",
        "    const char *name;",
        "    int32_t single_out;",
        "    int32_t nin;",
        "    int32_t nout;",
        "    const char *in_kinds;",
        "    const char *const *in_names;",
        "    const char *const *out_names;",
        "    int32_t (*fn)(const double *, double *, rm_spectralcore_detail *);",
        "} rm_mex_entry;",
        "",
    ]
    rows = []
    for tname, rname, f32, info in entries(bound):
        info["structs"] = structs
        slots = slots_of(info)
        outs = out_names(info, structs, f32=f32)
        if len(slots) > MAX_SLOTS or len(outs) > MAX_SLOTS:
            raise SystemExit("too many slots in " + rname)
        in_list = ", ".join(f'"{s[0]}"' for s in slots)
        out_list = ", ".join(f'"{o}"' for o in outs)
        out.extend(
            (
                adapter(rname, info, structs, f32=f32),
                f"static const char *const rm_in_{tname}[] = {{{in_list}}};",
                f"static const char *const rm_out_{tname}[] = {{{out_list}}};",
                "",
            )
        )
        single = 1 if (f32 and info["ret"] != "size_t" and info["result"] != "size_t") else 0
        kinds = "".join(sl[1] for sl in slots)
        rows.append(
            f'    {{"{tname}", {single}, {len(slots)}, {len(outs)}, "{kinds}", '
            f"rm_in_{tname}, rm_out_{tname}, rm_call_{tname}}},"
        )
    out.append("static const rm_mex_entry rm_mex_table[] = {")
    out += rows
    out.extend(
        (
            "};",
            "",
            "#define RM_MEX_COUNT ((int32_t)(sizeof rm_mex_table / sizeof rm_mex_table[0]))",
            "",
            "#endif",
        )
    )
    return "\n".join(out) + "\n"


def make_wrapper(name: str, info: dict, structs: dict) -> str:
    """Return the text of one wrapper file."""
    h1, argdoc, outdoc = DOCS[name]
    args = [a[0] for a in info["ins"]]
    outs = out_names(info, structs, f32=False)
    plain = info["result"] in (None, "size_t")
    spec = spec_of(info)
    lines = [
        "function out = {}({})".format(name, ", ".join(args)),
        f"% RICEMATH.SPECTRALCORE.{name.upper()}  {h1}",
        "%",
        "%   out = ricemath.spectralcore.{}({})".format(name, ", ".join(args)),
        "%",
        "%   Inputs (real arrays; a scalar is broadcast; a single input gives a single result):",
    ]
    lines.extend(f"%     {a}: {argdoc[a]}" for a in args)
    lines.append("%")
    if plain:
        lines.append("%   Output: out: {}, with the shape of the input.".format(outdoc["value"]))
    else:
        lines.append(
            "%   Output: out: struct with the C field names, each with the shape of the input:"
        )
        lines.extend(f"%     {o}: {outdoc[o]}" for o in outs)
    lines += [
        "%",
        "%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,",
        "%   null_pointer, internal) with the argument name and the reason of the C library.",
        "%",
        "% Copyright (c) 2026 Kevin J. Rice",
    ]
    names = "{}" if plain else "{{{}}}".format(", ".join(f"'{o}'" for o in outs))
    call = "out = ricemath_spectralcore_call('{}', {}, '{}', {});".format(
        name, names, spec, ", ".join(args)
    )
    lines.extend((call, "end"))
    return "\n".join(lines) + "\n"


BUF_DOCS = {
    "dft_direct": "Direct discrete Fourier transform of a complex vector.",
    "dft_direct_u": "Direct discrete Fourier transform with standard uncertainties.",
    "fft": "Fast Fourier transform of a complex vector.",
    "fft_u": "Fast Fourier transform with standard uncertainties.",
    "rfft": "Fourier transform of a real vector, the half spectrum.",
    "rfft_u": "Fourier transform of a real vector with standard uncertainties.",
    "irfft": "Inverse Fourier transform of a half spectrum to a real vector.",
    "irfft_u": "Inverse real Fourier transform with standard uncertainties.",
    "fftn_scratch_len": "Number of complex scratch items that fftn needs.",
    "rfftn_scratch_len": "Number of complex scratch items that rfftn needs.",
    "irfftn_scratch_len": "Number of complex scratch items that irfftn needs.",
    "rfftn": "Fourier transform of a real array over some axes, the half spectrum.",
    "rfftn_u": "Fourier transform of a real array with standard uncertainties.",
    "irfftn": "Inverse Fourier transform of a half spectrum to a real array.",
    "irfftn_u": "Inverse real array transform with standard uncertainties.",
    "fftn": "Fourier transform over some axes of a complex array.",
    "fftn_u": "Fourier transform over some axes, with standard uncertainties.",
    "fftfreq": "Frequencies of the bins of a Fourier transform.",
    "rfftfreq": "Frequencies of the bins of a real Fourier transform.",
    "fftshift": "Move the zero frequency to the centre.",
    "ifftshift": "Undo fftshift.",
    "real_transform": "Cosine or sine transform of a real vector.",
    "inverse_real_transform": "Inverse cosine or sine transform of a real vector.",
    "real_transform_u": "Cosine or sine transform with standard uncertainties.",
    "transform_axes_scratch_len": "Number of complex scratch items that transform_axes needs.",
    "transform_axes": "Transform each axis of a complex array with its own kind.",
    "transform_axes_u": "Transform each axis with its own kind, with standard uncertainties.",
    "fft_batch_scratch_len": "Number of complex scratch items that fft_batch needs.",
    "fft_batch": "Fourier transform of rows of unequal length.",
    "fft_batch_u": "Fourier transform of rows of unequal length, with uncertainties.",
    "hartley": "Hartley transform of a real vector.",
    "inverse_hartley": "Inverse Hartley transform of a real vector.",
    "hartley_u": "Hartley transform with standard uncertainties.",
    "mdct": "Modified discrete cosine transform of a block of 2N samples.",
    "imdct": "Inverse modified discrete cosine transform to a block of 2N samples.",
    "walsh_hadamard": "Walsh-Hadamard transform of a real vector.",
    "inverse_walsh_hadamard": "Inverse Walsh-Hadamard transform of a real vector.",
}
BUF_ARGDOC = {
    "x": "samples: a vector (complex or real as the function needs; an empty vector is allowed)",
    "std_dev": "standard uncertainty: one value, or one for each sample",
    "direction": "0 forward, 1 inverse",
    "norm": "0 backward, 1 ortho, 2 forward",
    "kind": "real transform code 0 to 15: DCT 1 to 4, DST 1 to 4, DCT 5 to 8, DST 5 to 8",
    "shape": "vector of the lengths of the axes (C order)",
    "axes": "vector of the axes to transform (zero based, as in the C library)",
    "kinds": "vector with one code for each axis: 0 none, 1 forward, 2 inverse, 3 real",
    "offsets": "vector of row starts, one more than the number of rows (zero based)",
    "spacing": "sample spacing",
    "n": "transform length (count)",
    "window": "window of 2N weights (a vector as long as the 2N-sample block)",
    "order": "code of the Walsh-Hadamard order",
    "out_len": "number of items of the result (count)",
}
BUF_OUT_KIND = {"C": "c", "R": "r", "V": "v", "N": "n"}


def make_buffer_wrapper(name: str, info: dict) -> str:
    """Return the text of one wrapper file of a function with slice arguments."""
    args = [i["name"] for i in info["ins"]]
    outs = [
        "{}:{}".format(o["name"], BUF_OUT_KIND[o["kind"]]) for o in info["outs"]
    ]
    spec = "".join(i["kind"] for i in info["ins"])
    lines = [
        "function out = {}({})".format(name, ", ".join(args)),
        f"% RICEMATH.SPECTRALCORE.{name.upper()}  {BUF_DOCS[name]}",
        "%",
        "%   out = ricemath.spectralcore.{}({})".format(name, ", ".join(args)),
        "%",
        "%   Inputs (real vectors; a complex vector may be complex; the C library does the work):",
    ]
    lines.extend(f"%     {a}: {BUF_ARGDOC[a]}" for a in args)
    lines.append("%")
    if len(outs) == 1:
        lines.append("%   Output: out: column vector (complex when the result is complex).")
    else:
        lines.append("%   Output: out: struct with the C names of the results:")
        lines.extend(f"%     {o.split(':')[0]}: column vector, or struct re, im, covariance"
                     for o in outs)
    lines += [
        "%",
        "%   Errors: ricemath:spectralcore:<kind name> (invalid_input, length, overflow,",
        "%   null_pointer, internal) with the argument name and the reason of the C library.",
        "%",
        "% Copyright (c) 2026 Kevin J. Rice",
        "out = ricemath_spectralcore_call('{}', '{}', '{}', {});".format(
            name, ",".join(outs), spec, ", ".join(args)
        ),
        "end",
    ]
    return "\n".join(lines) + "\n"


VERSION_M = """function out = version()
% RICEMATH.SPECTRALCORE.VERSION  Version text of the library.
%
%   out = ricemath.spectralcore.version()
%
%   Output: out: version text, the version of Cargo.toml.
%
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_spectralcore_mex('version');
end
"""


def generate() -> tuple[dict, dict, list]:
    """Return the generated files, the bound functions and the skipped ones."""
    text = HEADER.read_text()
    bound, skipped, structs = collect(text)
    files = {
        OUT / "ricemath_spectralcore_mex_table.h": make_table(bound, structs),
        OUT / "miss_hit.cfg": "enable: false\n",
        OUT / "+ricemath" / "+spectralcore" / "version.m": VERSION_M,
    }
    files[OUT / "ricemath_spectralcore_mex_buffers.h"] = make_buffer_table()
    for name, info in BUFFERS.items():
        files[OUT / "+ricemath" / "+spectralcore" / (name + ".m")] = make_buffer_wrapper(
            name, info
        )
    for name, info in bound.items():
        files[OUT / "+ricemath" / "+spectralcore" / (name + ".m")] = make_wrapper(
            name, info, structs
        )
    return files, bound, skipped


def main(argv: list[str]) -> int:
    """Run the command line."""
    files, bound, skipped = generate()
    if "--list" in argv:
        print("\n".join(sorted([*bound, *BUFFERS])))
    elif "--list-skipped" in argv:
        print("\n".join("{}: {}".format(*s) for s in skipped))
    elif "--check" in argv:
        bad = 0
        for path, content in sorted(files.items()):
            old = path.read_text() if path.exists() else ""
            if old != content:
                bad += 1
                rel = str(path.relative_to(ROOT))
                sys.stdout.writelines(
                    difflib.unified_diff(
                        old.splitlines(keepends=True),
                        content.splitlines(keepends=True),
                        rel,
                        rel + " (generated)",
                    )
                )
        known = {p.resolve() for p in files}
        for path in OUT.rglob("*"):
            if path.is_file() and path.resolve() not in known:
                bad += 1
                print("stale file: " + str(path.relative_to(ROOT)))
        if bad:
            print("matlab/generated is out of date: run tools/matlab/gen_mex.py")
            return 1
    else:
        for path, content in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
