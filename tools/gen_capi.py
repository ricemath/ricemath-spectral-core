"""Write capi/include/ricemath_spectral_core.h from the exports of capi/src/lib.rs.

Usage: gen_capi.py            write the header
       gen_capi.py --check    exit 1 when the committed header differs, or when the exports of the
                              Rust source and the signatures here are not the same set
       gen_capi.py --example  read the output of the example program on stdin and compare it,
                              and the program text, with docs/c-api.md
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_spectral_core.h"
SOURCE = ROOT / "capi/src/lib.rs"
DOC = ROOT / "docs/c-api.md"
EXAMPLE = ROOT / "capi/tests/example.c"

# Name, result, arguments. T is the float, C a complex number, V a variance, P a polar result.
TYPED = [
    ("dft_direct", "int32_t",
        ("const C *x, size_t x_len, int32_t direction, int32_t norm, C *out, "
        "size_t out_len")),
    ("dft_direct_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
        "int32_t direction, int32_t norm, C *out, size_t out_len, V *variance, "
        "size_t variance_len")),
    ("fft", "int32_t",
        ("const C *x, size_t x_len, int32_t direction, int32_t norm, C *out, "
        "size_t out_len, C *scratch, size_t scratch_len")),
    ("fft_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
        "int32_t direction, int32_t norm, C *out, size_t out_len, V *variance, "
        "size_t variance_len, C *scratch, size_t scratch_len")),
    ("rfft", "int32_t",
        ("const T *x, size_t x_len, int32_t norm, C *out, size_t out_len, C *scratch, "
        "size_t scratch_len")),
    ("rfft_u", "int32_t",
        ("const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, int32_t norm, "
        "C *out, size_t out_len, V *variance, size_t variance_len, C *scratch, "
        "size_t scratch_len")),
    ("irfft", "int32_t",
        ("const C *x, size_t x_len, int32_t norm, T *out, size_t out_len, C *scratch, "
        "size_t scratch_len")),
    ("irfft_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, int32_t norm, "
        "T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len, C *scratch, "
        "size_t scratch_len")),
    ("real_transform", "int32_t",
        ("const T *x, size_t x_len, int32_t kind, int32_t norm, T *out, size_t out_len, "
        "C *scratch, size_t scratch_len")),
    ("inverse_real_transform", "int32_t",
        ("const T *x, size_t x_len, int32_t kind, int32_t norm, T *out, size_t out_len, "
        "C *scratch, size_t scratch_len")),
    ("real_transform_u", "int32_t",
        ("const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, int32_t kind, "
        "int32_t norm, T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len, "
        "C *scratch, size_t scratch_len")),
    ("fftn", "int32_t",
        ("const C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
        "size_t axes_len, int32_t direction, int32_t norm, C *out, size_t out_len, "
        "C *scratch, size_t scratch_len")),
    ("fftn_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, "
        "int32_t direction, int32_t norm, C *out, size_t out_len, V *variance, "
        "size_t variance_len, C *scratch, size_t scratch_len")),
    ("rfftn", "int32_t",
        ("const T *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
        "size_t axes_len, int32_t norm, C *out, size_t out_len, C *scratch, "
        "size_t scratch_len")),
    ("rfftn_u", "int32_t",
        ("const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, "
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, "
        "int32_t norm, C *out, size_t out_len, V *variance, size_t variance_len, "
        "C *scratch, size_t scratch_len")),
    ("irfftn", "int32_t",
        ("const C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
        "size_t axes_len, int32_t norm, T *out, size_t out_len, C *scratch, "
        "size_t scratch_len")),
    ("irfftn_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len, "
        "int32_t norm, T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len, "
        "C *scratch, size_t scratch_len")),
    ("hartley", "int32_t", "const T *x, size_t x_len, int32_t norm, T *out, size_t out_len"),
    ("inverse_hartley", "int32_t",
        "const T *x, size_t x_len, int32_t norm, T *out, size_t out_len"),
    ("hartley_u", "int32_t",
        ("const T *x, size_t x_len, const T *std_dev, size_t std_dev_len, int32_t norm, "
        "T *out, size_t out_len, T *out_std_dev, size_t out_std_dev_len")),
    ("mdct", "int32_t",
        "const T *x, size_t x_len, const T *window, size_t window_len, T *out, size_t out_len"),
    ("imdct", "int32_t",
        "const T *x, size_t x_len, const T *window, size_t window_len, T *out, size_t out_len"),
    ("walsh_hadamard", "int32_t",
        "const T *x, size_t x_len, int32_t order, int32_t norm, T *out, size_t out_len"),
    ("inverse_walsh_hadamard", "int32_t",
        "const T *x, size_t x_len, int32_t order, int32_t norm, T *out, size_t out_len"),
    ("fftfreq", "int32_t", "T spacing, T *out, size_t out_len"),
    ("rfftfreq", "int32_t", "size_t n, T spacing, T *out, size_t out_len"),
    ("fftshift", "int32_t",
        ("C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
        "size_t axes_len")),
    ("ifftshift", "int32_t",
        ("C *x, size_t x_len, const size_t *shape, size_t ndim, const size_t *axes, "
        "size_t axes_len")),
    ("transform_axes", "int32_t",
        ("const C *x, size_t x_len, const size_t *shape, size_t ndim, "
        "const int32_t *kinds, size_t kinds_len, int32_t norm, C *out, size_t out_len, "
        "C *scratch, size_t scratch_len")),
    ("transform_axes_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
        "const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len, "
        "int32_t norm, C *out, size_t out_len, V *variance, size_t variance_len, "
        "C *scratch, size_t scratch_len")),
    ("fft_batch", "int32_t",
        ("const C *x, size_t x_len, const size_t *offsets, size_t offsets_len, "
        "int32_t direction, int32_t norm, C *out, size_t out_len, C *scratch, "
        "size_t scratch_len")),
    ("fft_batch_u", "int32_t",
        ("const C *x, size_t x_len, const C *std_dev, size_t std_dev_len, "
        "const size_t *offsets, size_t offsets_len, int32_t direction, int32_t norm, "
        "C *out, size_t out_len, V *variance, size_t variance_len, C *scratch, "
        "size_t scratch_len")),
    ("polar", "int32_t", "C value, V variance, P *out"),
]
PLAIN = [
    ("fft_scratch_len", "size_t", "size_t n", False),
    ("real_scratch_len", "size_t", "size_t n, int32_t kind", False),
    ("fftn_scratch_len", "size_t",
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len", False),
    ("rfftn_scratch_len", "size_t",
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len", False),
    ("irfftn_scratch_len", "size_t",
        "const size_t *shape, size_t ndim, const size_t *axes, size_t axes_len", False),
    ("transform_axes_scratch_len", "size_t",
        "const size_t *shape, size_t ndim, const int32_t *kinds, size_t kinds_len", False),
    ("fft_batch_scratch_len", "size_t", "const size_t *offsets, size_t offsets_len", False),
    ("next_fast_len", "int32_t", "size_t n, size_t *out", True),
]
DETAIL = "rm_spectralcore_detail *detail"

PRELUDE = """\
/* Generated by tools/gen_capi.py from capi/src/lib.rs. Do not edit. */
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
    return found


def header() -> str:
    """Give the text of the header."""
    parts = [PRELUDE, STRUCTS.format(b="64", t="double"), STRUCTS.format(b="32", t="float")]
    parts.extend(f"{decl}\n\n" for decl in declarations().values())
    parts.append("#ifdef __cplusplus\n}\n#endif\n\n#endif\n")
    return "".join(parts)


def exports_of_source() -> set[str]:
    """Give the names of the exports that the Rust source holds."""
    text = SOURCE.read_text(encoding="utf-8")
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
        HEADER.write_text(header(), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
