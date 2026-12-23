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
            "kind": "kind code 0 to 7: DCT 1 to 4, DST 1 to 4",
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


def collect(text: str) -> tuple[dict, list, dict]:
    """Parse the header into the bound functions, the skipped ones and the structs."""
    structs = parse_structs(text)
    funcs = parse_functions(text)
    names = {f[1] for f in funcs}
    bound, skipped = {}, []
    for ret, name, args in funcs:
        if name.endswith("_f32"):
            continue
        info = classify(ret, args, structs)
        if isinstance(info, str):
            skipped.append((name, info))
            continue
        info["f32"] = (name + "_f32") in names
        info["ret"] = ret
        info["args"] = args
        info["structs"] = structs
        bound[name] = info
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
    for name, info in bound.items():
        files[OUT / "+ricemath" / "+spectralcore" / (name + ".m")] = make_wrapper(
            name, info, structs
        )
    return files, bound, skipped


def main(argv: list[str]) -> int:
    """Run the command line."""
    files, bound, skipped = generate()
    if "--list" in argv:
        print("\n".join(sorted(bound)))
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
