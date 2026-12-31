"""Write capi/include/ricemath_spectral_core.h from the exports of capi/src/lib.rs.

Usage: gen_capi.py            write the header
       gen_capi.py --check    exit 1 when the committed header differs, or when the exports of the
                              Rust source and the signatures here are not the same set
       gen_capi.py --example  read the output of the example program on stdin and compare it,
                              and the program text, with docs/c-api.md
"""

import csv
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_spectral_core.h"
SOURCE = ROOT / "capi/src/lib.rs"
DOC = ROOT / "docs/c-api.md"
EXAMPLE = ROOT / "capi/tests/example.c"

# Name, result, arguments. T is the float, C a complex number, V a variance, P a polar result.
TYPED = [
    (
        "dft_direct",
        "int32_t",
        (
            "const C *x, size_t x_len, int32_t direction, int32_t norm, C *out, "
            "size_t out_len"
        ),
    ),
    (
        "dft_direct_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
            "int32_t direction, int32_t norm, C *out, size_t out_len, V *variance, "
            "size_t variance_len"
        ),
    ),
    (
        "fft",
        "int32_t",
        (
            "const C *x, size_t x_len, int32_t direction, int32_t norm, C *out, "
            "size_t out_len, C *scratch, size_t scratch_len"
        ),
    ),
    (
        "fft_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
            "int32_t direction, int32_t norm, C *out, size_t out_len, V *variance, "
            "size_t variance_len, C *scratch, size_t scratch_len"
        ),
    ),
    (
        "rfft",
        "int32_t",
        (
            "const T *x, size_t x_len, int32_t norm, C *out, size_t out_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "rfft_u",
        "int32_t",
        (
            "const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, int32_t norm, "
            "C *out, size_t out_len, V *variance, size_t variance_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "irfft",
        "int32_t",
        (
            "const C *x, size_t x_len, int32_t norm, T *out, size_t out_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "irfft_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, int32_t norm, "
            "T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "real_transform",
        "int32_t",
        (
            "const T *x, size_t x_len, int32_t kind, int32_t norm, T *out, size_t out_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "inverse_real_transform",
        "int32_t",
        (
            "const T *x, size_t x_len, int32_t kind, int32_t norm, T *out, size_t out_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "real_transform_u",
        "int32_t",
        (
            "const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, int32_t kind, "
            "int32_t norm, T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "fftn",
        "int32_t",
        (
            "const C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
            "size_t axes_len, int32_t direction, int32_t norm, C *out, size_t out_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "fftn_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
            "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, "
            "int32_t direction, int32_t norm, C *out, size_t out_len, V *variance, "
            "size_t variance_len, C *scratch, size_t scratch_len"
        ),
    ),
    (
        "rfftn",
        "int32_t",
        (
            "const T *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
            "size_t axes_len, int32_t norm, C *out, size_t out_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "rfftn_u",
        "int32_t",
        (
            "const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, "
            "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, "
            "int32_t norm, C *out, size_t out_len, V *variance, size_t variance_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "irfftn",
        "int32_t",
        (
            "const C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
            "size_t axes_len, int32_t norm, T *out, size_t out_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "irfftn_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
            "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, "
            "int32_t norm, T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "hartley",
        "int32_t",
        "const T *x, size_t x_len, int32_t norm, T *out, size_t out_len",
    ),
    (
        "inverse_hartley",
        "int32_t",
        "const T *x, size_t x_len, int32_t norm, T *out, size_t out_len",
    ),
    (
        "hartley_u",
        "int32_t",
        (
            "const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, int32_t norm, "
            "T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len"
        ),
    ),
    (
        "mdct",
        "int32_t",
        "const T *x, size_t x_len, const T *window, size_t window_len, T *out, size_t out_len",
    ),
    (
        "imdct",
        "int32_t",
        "const T *x, size_t x_len, const T *window, size_t window_len, T *out, size_t out_len",
    ),
    (
        "walsh_hadamard",
        "int32_t",
        "const T *x, size_t x_len, int32_t order, int32_t norm, T *out, size_t out_len",
    ),
    (
        "inverse_walsh_hadamard",
        "int32_t",
        "const T *x, size_t x_len, int32_t order, int32_t norm, T *out, size_t out_len",
    ),
    ("fftfreq", "int32_t", "T spacing, T *out, size_t out_len"),
    ("rfftfreq", "int32_t", "size_t n, T spacing, T *out, size_t out_len"),
    (
        "fftshift",
        "int32_t",
        (
            "C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
            "size_t axes_len"
        ),
    ),
    (
        "ifftshift",
        "int32_t",
        (
            "C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
            "size_t axes_len"
        ),
    ),
    (
        "transform_axes",
        "int32_t",
        (
            "const C *x, size_t x_len, const size_t *shape, size_t ndim, "
            "const int32_t *kinds, size_t kinds_len, int32_t norm, C *out, size_t out_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "transform_axes_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
            "const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len, "
            "int32_t norm, C *out, size_t out_len, V *variance, size_t variance_len, "
            "C *scratch, size_t scratch_len"
        ),
    ),
    (
        "fft_batch",
        "int32_t",
        (
            "const C *x, size_t x_len, const size_t *offsets, size_t offsets_len, "
            "int32_t direction, int32_t norm, C *out, size_t out_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    (
        "fft_batch_u",
        "int32_t",
        (
            "const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
            "const size_t *offsets, size_t offsets_len, int32_t direction, int32_t norm, "
            "C *out, size_t out_len, V *variance, size_t variance_len, C *scratch, "
            "size_t scratch_len"
        ),
    ),
    ("polar", "int32_t", "C value, V variance, P *out"),
]
PLAIN = [
    ("fft_scratch_len", "size_t", "size_t n", False),
    ("real_scratch_len", "size_t", "size_t n, int32_t kind", False),
    (
        "fftn_scratch_len",
        "size_t",
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len",
        False,
    ),
    (
        "rfftn_scratch_len",
        "size_t",
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len",
        False,
    ),
    (
        "irfftn_scratch_len",
        "size_t",
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len",
        False,
    ),
    (
        "transform_axes_scratch_len",
        "size_t",
        "const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len",
        False,
    ),
    (
        "fft_batch_scratch_len",
        "size_t",
        "const size_t *offsets, size_t offsets_len",
        False,
    ),
    ("next_fast_len", "int32_t", "size_t n, size_t *out", True),
]
DETAIL = "rm_spectralcore_detail *detail"

PRELUDE = """\
/* @generated by tools/gen_capi.py from capi/src/lib.rs. Do not edit. */
#ifndef RICEMATH_SPECTRAL_CORE_H
#define RICEMATH_SPECTRAL_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Status codes: the result of each function. */
#define RM_SPECTRALCORE_OK 0
#define RM_SPECTRALCORE_INVALID_INPUT 1
#define RM_SPECTRALCORE_LENGTH 2
#define RM_SPECTRALCORE_OVERFLOW 3
#define RM_SPECTRALCORE_NULL_POINTER 4
#define RM_SPECTRALCORE_INTERNAL 5

/* The direction argument. */
#define RM_SPECTRALCORE_FORWARD 0
#define RM_SPECTRALCORE_INVERSE 1

/* The norm argument. */
#define RM_SPECTRALCORE_NORM_BACKWARD 0
#define RM_SPECTRALCORE_NORM_ORTHO 1
#define RM_SPECTRALCORE_NORM_FORWARD 2

/* The kind argument of the real transforms. */
#define RM_SPECTRALCORE_DCT1 0
#define RM_SPECTRALCORE_DCT2 1
#define RM_SPECTRALCORE_DCT3 2
#define RM_SPECTRALCORE_DCT4 3
#define RM_SPECTRALCORE_DST1 4
#define RM_SPECTRALCORE_DST2 5
#define RM_SPECTRALCORE_DST3 6
#define RM_SPECTRALCORE_DST4 7
#define RM_SPECTRALCORE_DCT5 8
#define RM_SPECTRALCORE_DCT6 9
#define RM_SPECTRALCORE_DCT7 10
#define RM_SPECTRALCORE_DCT8 11
#define RM_SPECTRALCORE_DST5 12
#define RM_SPECTRALCORE_DST6 13
#define RM_SPECTRALCORE_DST7 14
#define RM_SPECTRALCORE_DST8 15

/* The order argument of the Walsh-Hadamard transform. */
#define RM_SPECTRALCORE_WALSH_NATURAL 0
#define RM_SPECTRALCORE_WALSH_SEQUENCY 1

/* An item of the kinds list of transform_axes: 0 none, 1 forward, 2 inverse, or 3 plus a kind. */
#define RM_SPECTRALCORE_AXIS_NONE 0
#define RM_SPECTRALCORE_AXIS_FORWARD 1
#define RM_SPECTRALCORE_AXIS_INVERSE 2
#define RM_SPECTRALCORE_AXIS_REAL 3

/* The most axes in a kinds list. */
#define RM_SPECTRALCORE_MAX_AXES 32

/* The detail of an error. The strings end with a zero byte. */
typedef struct rm_spectralcore_detail {
    int32_t kind;
    char argument[32];
    char reason[64];
} rm_spectralcore_detail;

"""

RATIO = """\
/* Exact input numerator and denominator. A denominator of zero is invalid. */
typedef struct rm_ratio {
    int64_t num;
    int64_t den;
} rm_ratio;

"""

STRUCTS = """\
typedef struct rm_spectralcore_c{b} {{
    {t} re;
    {t} im;
}} rm_spectralcore_c{b};

typedef struct rm_spectralcore_variance{b} {{
    {t} re;
    {t} im;
    {t} covariance;
}} rm_spectralcore_variance{b};

typedef struct rm_spectralcore_polar{b} {{
    {t} amplitude;
    {t} amplitude_std_dev;
    {t} phase;
    {t} phase_std_dev;
}} rm_spectralcore_polar{b};

"""


def expand(text: str, bits: str, ctype: str) -> str:
    """Replace the placeholders T, C, V and P in an argument list."""
    names = {
        "T": ctype,
        "C": f"rm_spectralcore_c{bits}",
        "V": f"rm_spectralcore_variance{bits}",
        "P": f"rm_spectralcore_polar{bits}",
    }
    return re.sub(r"\b([TCVP])\b(?= ?\*?\w)", lambda m: names[m.group(1)], text)


FORMS = ROOT / "capi/src/generated/number_forms.rs"
NATIVE_TESTS = ROOT / "capi/tests/generated/native_forms.rs"


def number_rows() -> list[dict[str, str]]:
    """Read the shared list. A dash never creates a new binding."""
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def number_bindings() -> list[tuple[str, str, str, str]]:
    """Select forms whose input buffers fit the present C binding."""
    found = []
    typed = {name: args for name, _, args in TYPED}
    for row in number_rows():
        name = row["function"]
        for column, suffix, ctype in (
            ("ratio", "ratio", "rm_ratio"),
            ("integer", "i64", "int64_t"),
        ):
            if row[column] == "-":
                continue
            args = typed.get(name, "")
            if row["ratio"] != "rounded" or name not in ("rfft", "rfftn"):
                message = f"{name}: add a binding or a page reason for {column}"
                raise ValueError(message)
            args = expand(args, "64", "double").replace(
                "const double *x", f"const {ctype} *x"
            )
            args += ", double *work, size_t work_len"
            found.append((name, suffix, ctype, args))
    return found


def number_source() -> str:
    """Generate the wrappers from the shared list and the C argument table."""
    parts = [
        "// @generated by tools/gen_capi.py. Do not edit.\nuse super::{Complex, Detail, ExactNumber, Ratio, fill_numbers, finish, norm_of, ratio_real, rfft, rfftn, ro, rw};\n"
    ]
    types = {
        "size_t": "usize",
        "int32_t": "i32",
        "int64_t": "i64",
        "double": "f64",
        "rm_ratio": "Ratio",
        "rm_spectralcore_c64": "Complex<f64>",
    }
    for name, suffix, _, args in number_bindings():
        params, call = [], []
        for arg in args.split(", "):
            match = re.fullmatch(r"(const )?(\w+) (\*?)(\w+)", arg)
            if not match:
                raise ValueError(arg)
            const, ctype, pointer, param = match.groups()
            rust_type = types[ctype]
            if pointer:
                rust_type = ("*const " if const else "*mut ") + rust_type
                getter = "ro" if const else "rw"
                length = "ndim" if param == "shape" else f"{param}_len"
                call.append(
                    f'        let {param} = {getter}({param}, {length}, "{param}")?;'
                )
            params.append(f"    {param}: {rust_type},")
        convert = "ratio_real(*value)" if suffix == "ratio" else "value.to_f64()"
        call.append(f"        let x = fill_numbers(x, work, |value| {convert})?;")
        middle = "shape, axes, " if name == "rfftn" else ""
        call += [
            f"        {name}(x, {middle}norm_of(norm)?, out, scratch)?;",
            "        Ok(())",
        ]
        full = f"rm_spectralcore_{name}_{suffix}"
        parts.append(f"""
/// The `{suffix}` form of `{name}`. See the Number types section of `docs/c-api.md`.
/// `work` needs at least `x_len` doubles. The result is the rounded plain result.
/// Invalid ratios and integers that f64 cannot hold give status 1. Short buffers give status 2.
/// The examples and boundary inputs are tested in `capi/tests/number_forms.rs`.
///
/// # Safety
/// Each pointer refers to its stated number of aligned items, or is null for length zero.
/// Writable buffers do not overlap any other argument. `detail` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {full}(
{chr(10).join(params)}
    detail: *mut Detail,
) -> i32 {{
    finish(detail, || {{
{chr(10).join(call)}
    }})
}}
""")
    result = subprocess.run(
        [
            shutil.which("rustfmt") or "/usr/bin/rustfmt",
            "--edition",
            "2024",
            "--emit",
            "stdout",
        ],
        input="".join(parts),
        text=True,
        capture_output=True,
        check=True,
    )
    return result.stdout


def example_tests() -> str:
    """Generate one native f32 comparison for each example in the shared list."""
    parts = ["// @generated by tools/gen_capi.py. Do not edit.\n"]
    typed = {name: args for name, _, args in TYPED}
    for row in number_rows():
        name, example = row["function"], row["example"]
        if row["f32"] == "-" or not example:
            continue
        # Split only at commas outside arrays and calls.
        items, depth, start = [], 0, 0
        for index, char in enumerate(example):
            depth += (char in "([{") - (char in ")]}")
            if char == "," and depth == 0:
                items.append(example[start:index].strip())
                start = index + 1
        items.append(example[start:].strip())
        params = [arg.split()[-1].lstrip("*") for arg in typed[name].split(", ")]
        real_params = [p for p in params if not p.endswith("_len") and p != "ndim"]
        if len(items) != len(real_params):
            raise ValueError(name)
        setup, rust_call, c_call, outputs = [], [], {}, []
        for param, item in zip(real_params, items, strict=True):
            if item.startswith("&"):
                mutable = item.startswith("&mut ")
                value = item.removeprefix("&mut ").removeprefix("&")
                if mutable:
                    setup += [
                        f"    let mut want_{param} = {value};",
                        f"    let mut got_{param} = {value};",
                    ]
                    rust_call.append(f"&mut want_{param}")
                    c_call[param] = f"got_{param}.as_mut_ptr()"
                    c_call[param + "_len"] = f"got_{param}.len()"
                    if param == "out":
                        outputs.append(param)
                else:
                    setup.append(f"    let {param} = {value};")
                    rust_call.append(f"&{param}")
                    c_call[param] = f"{param}.as_ptr()"
                    c_call["ndim" if param == "shape" else param + "_len"] = (
                        f"{param}.len()"
                    )
            else:
                rust_call.append(item)
                # The numeric enum codes are the existing C interface codes.
                codes = {
                    "Norm::Backward": "0",
                    "RealKind::Dct1": "0",
                    "RealKind::Dct2": "1",
                    "WalshOrder::Natural": "0",
                }
                c_call[param] = codes.get(item, item)
        parts.append(f"\n#[test]\nfn {name}_single_example() {{\n" + "\n".join(setup))
        parts.append(
            f"\n    ricemath_spectral_core::{name}::<f32>({', '.join(rust_call)}).unwrap();\n"
        )
        args = ", ".join(c_call[p] for p in params)
        parts.append(
            "    // SAFETY: the arrays are live and disjoint; each pointer has its array length.\n"
        )
        parts.append(
            f"    let status = unsafe {{ ricemath_spectral_core_capi::rm_spectralcore_{name}_f32({args}, core::ptr::null_mut()) }};\n"
        )
        parts.append("    assert_eq!(status, 0);\n")
        parts.extend(f"    assert_eq!(got_{out}, want_{out});\n" for out in outputs)
        parts.append("}\n")
    text = "".join(parts)
    names = [
        name
        for name in ("Complex", "Norm", "RealKind", "WalshOrder")
        if name + "::" in text
    ]
    text = text.replace(
        "Do not edit.\n",
        f"Do not edit.\nuse ricemath_spectral_core::{{{', '.join(names)}}};\n",
        1,
    )
    return subprocess.run(
        [
            shutil.which("rustfmt") or "/usr/bin/rustfmt",
            "--edition",
            "2024",
            "--emit",
            "stdout",
        ],
        input=text,
        text=True,
        capture_output=True,
        check=True,
    ).stdout


def declarations() -> dict[str, str]:
    """Every export: its name and its C declaration."""
    found: dict[str, str] = {}
    for name, result, args in TYPED:
        for suffix, bits, ctype in (("", "64", "double"), ("_f32", "32", "float")):
            full = f"rm_spectralcore_{name}{suffix}"
            found[full] = f"{result} {full}({expand(args, bits, ctype)}, {DETAIL});"
    for name, result, args, has_detail in PLAIN:
        full = f"rm_spectralcore_{name}"
        tail = f", {DETAIL}" if has_detail else ""
        found[full] = f"{result} {full}({args}{tail});"
    for name, suffix, _, args in number_bindings():
        full = f"rm_spectralcore_{name}_{suffix}"
        found[full] = f"int32_t {full}({args}, {DETAIL});"
    return found


def header() -> str:
    """Give the text of the header."""
    parts = [
        PRELUDE,
        RATIO,
        STRUCTS.format(b="64", t="double"),
        STRUCTS.format(b="32", t="float"),
    ]
    parts.extend(f"{decl}\n\n" for decl in declarations().values())
    parts.append("#ifdef __cplusplus\n}\n#endif\n\n#endif\n")
    return "".join(parts)


def exports_of_source() -> set[str]:
    """Give the names of the exports that the Rust source holds."""
    text = SOURCE.read_text(encoding="utf-8") + number_source()
    return set(re.findall(r"\brm_spectralcore_[a-z0-9_]+\b", text))


def example_blocks() -> tuple[str, str]:
    """Give the C program and its output: the first two fenced blocks after the example heading."""
    doc = DOC.read_text(encoding="utf-8").split("## Example", 1)[1]
    blocks = re.findall(r"```(?:c|text)\n(.*?)```", doc, re.DOTALL)
    return blocks[0], blocks[1]


def faults(command: list[str]) -> list[str]:
    """Give the faults found by a command; an empty list means success."""
    found: list[str] = []
    declared = set(declarations())
    in_source = exports_of_source()
    if declared != in_source:
        found.append(f"exports differ: {sorted(declared ^ in_source)}")
    if command == ["--check"] and HEADER.read_text(encoding="utf-8") != header():
        found.append("the committed header differs; run tools/gen_capi.py")
    if command == ["--check"] and (
        not FORMS.is_file() or FORMS.read_text(encoding="utf-8") != number_source()
    ):
        found.append("the generated number forms differ; run tools/gen_capi.py")
    if command == ["--check"] and (
        not NATIVE_TESTS.is_file()
        or NATIVE_TESTS.read_text(encoding="utf-8") != example_tests()
    ):
        found.append("the generated example tests differ; run tools/gen_capi.py")
    if command == ["--example"]:
        program, output = example_blocks()
        if program != EXAMPLE.read_text(encoding="utf-8"):
            found.append("docs/c-api.md has a different example program")
        if output != sys.stdin.read():
            found.append("the output of the example differs from docs/c-api.md")
    return found


def main(argv: list[str]) -> int:
    """Run the command of `argv` and give the exit status."""
    found = faults(argv)
    if found:
        sys.stderr.write("gen_capi: " + "; ".join(found) + "\n")
        return 1
    if not argv:
        FORMS.parent.mkdir(parents=True, exist_ok=True)
        FORMS.write_text(number_source(), encoding="utf-8")
        NATIVE_TESTS.parent.mkdir(parents=True, exist_ok=True)
        NATIVE_TESTS.write_text(example_tests(), encoding="utf-8")
        HEADER.write_text(header(), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
