# C API of ricemath-spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

The crate `ricemath-spectral-core-capi` in `capi/` is the C library. It is the base of the other languages. The header is `capi/include/ricemath_spectral_core.h`.

## Build and link

```sh
cargo build --release -p ricemath-spectral-core-capi
cc -std=c99 -I capi/include program.c target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm -o program
```

The build makes `libricemath_spectral_core_capi.a` (static) and `libricemath_spectral_core_capi.so` (shared) in `target/release/`. A C++ program can include the same header.

A program finds the shared library through its name, not through the build folder. On Linux the library has the SONAME `libricemath_spectral_core_capi.so`, and on macOS its install name is `@rpath/libricemath_spectral_core_capi.dylib`, so a program looks in the standard folders or in an rpath that you set.

## Download an archive

Each tag `v*` or `c-v*` publishes one archive for each platform, with a `SHA256SUMS.txt` file. Each archive has the shared and the static library in `lib/`, the header in `include/` and the licences.

1. Download the archive of your platform and `SHA256SUMS.txt` from the release.
2. Check it: `sha256sum -c --ignore-missing SHA256SUMS.txt`.
3. Unpack it. Compile with `cc -I <dir>/include program.c <dir>/lib/libricemath_spectral_core_capi.a -ldl -lpthread -lm -o program`.
4. To use the shared library, add `-L <dir>/lib -lricemath_spectral_core_capi` and set `LD_LIBRARY_PATH` (Linux) or `DYLD_LIBRARY_PATH` (macOS). On Windows, link `ricemath_spectral_core_capi.dll.lib` and put the DLL next to the program.

Platforms:

| Platform | Target | Archive |
|---|---|---|
| Linux x86_64 | `x86_64-unknown-linux-gnu` | `.tar.gz` |
| Linux aarch64 | `aarch64-unknown-linux-gnu` | `.tar.gz` |
| macOS x86_64 | `x86_64-apple-darwin` | `.tar.gz` |
| macOS aarch64 | `aarch64-apple-darwin` | `.tar.gz` |
| Windows x86_64 | `x86_64-pc-windows-msvc` | `.zip` |
| Windows aarch64 | `aarch64-pc-windows-msvc` | `.zip` |

## Rules of every function

- The name is `rm_spectralcore_<name>` for `double`, and `rm_spectralcore_<name>_f32` for `float`. The names of the Rust crate stay: `fft`, `fft_u`, `rfft`, and so on.
- A slice is a pointer and a length (`size_t`). A pointer can be null only when its length is 0. An output must not overlap another argument.
- A complex number is `rm_spectralcore_c64` (or `c32`): `re` and then `im`. A variance is `rm_spectralcore_variance64` (or `32`): `re`, `im` and `covariance`.
- Each function that can fail returns an `int32_t` status, and its last argument is `rm_spectralcore_detail *detail`. The pointer can be null.
- The library has no thread-local state and no global state. It does not allocate. A panic does not cross the C boundary: it becomes status 5. You can call the functions from many threads at the same time when the output buffers are different.
- No function has a 128-bit integer argument. A Rust `usize` is `size_t`. A generic Rust float is `double` or `float`. No function writes text: the detail struct holds the text in fixed C arrays.
- A function that returns an error leaves its outputs unchanged. The function `rm_spectralcore_next_fast_len` writes its result only on success.
- Scratch space is a buffer of the caller. Get its size from `rm_spectralcore_fft_scratch_len(n)`, `rm_spectralcore_real_scratch_len(n, kind)`, `rm_spectralcore_fftn_scratch_len`, `rm_spectralcore_transform_axes_scratch_len` or `rm_spectralcore_fft_batch_scratch_len`. A size function returns 0 for a bad argument. The size is a number of complex values.

## Errors

| Status | Name | Meaning |
| --- | --- | --- |
| 0 | `RM_SPECTRALCORE_OK` | Success. |
| 1 | `RM_SPECTRALCORE_INVALID_INPUT` | An argument breaks an input rule. A bad `std_dev` gives this status and the argument name `std_dev`. |
| 2 | `RM_SPECTRALCORE_LENGTH` | A slice has the wrong length. |
| 3 | `RM_SPECTRALCORE_OVERFLOW` | A result does not fit. |
| 4 | `RM_SPECTRALCORE_NULL_POINTER` | A pointer is null and its length is not 0. |
| 5 | `RM_SPECTRALCORE_INTERNAL` | Any other failure. |

The detail struct has `kind` (the same as the status), `argument` (the name of the argument) and `reason` (a short text). Both strings end with a zero byte. A successful call sets `kind` to 0 and the strings to empty.

## Codes

- `direction`: 0 forward, 1 inverse.
- `norm`: 0 backward, 1 ortho, 2 forward (the names of numpy).
- `kind` of the real transforms: 0 to 3 are DCT 1 to 4, 4 to 7 are DST 1 to 4, 8 to 11 are DCT 5 to 8, 12 to 15 are DST 5 to 8. Types 5 to 8 cost `n^2` and need no scratch. In a `kinds` list only 0 to 7 are allowed.
- `order` of the Walsh-Hadamard transform: 0 natural, 1 sequency.
- An item of a `kinds` list: 0 no transform, 1 forward Fourier, 2 inverse Fourier, 3 plus a `kind` from 0 to 7 for a real transform. A list has at most 32 items.

## Uncertainty

Each function `f` that takes measured samples has a function `f_u`. The value part has the same bits as `f`. `std_dev` has one standard uncertainty for each sample, or one value for all samples, in the unit of the sample. Each value is finite and not negative. A complex sample has one value for the real part and one for the imaginary part. The errors of two samples are independent.

For a complex output the result is a variance struct for each output. For a real output it is a standard uncertainty. For a linear transform the values are exact. `rm_spectralcore_polar(value, variance, out, detail)` gives the amplitude and the phase with their standard uncertainties by the first derivative. At a value that is zero within its uncertainty it returns status 1 and the argument name `value`.

## Number types

The plain form takes `double`. Add `_f32` for `float` inputs and outputs.
These forms use the same native arithmetic as before.
A value above the range of `float` cannot be a finite `float` input.
The input check rejects an infinity with status 1.

Add `_ratio` for exact input fractions. Each input is an `rm_ratio` with
`int64_t num` and `int64_t den`. A zero denominator gives status 1.
Add `_i64` for integer inputs. An `int32_t` fits in this form with no loss.
These names are necessary because C can change an `int64_t` to `double`
without a message, including integers above 2^53.
The forms reject an integer that `double` cannot hold exactly.
For example, 9007199254740993 gives status 1. This also applies to a fraction
that reduces to that integer. Other fractions are rounded once to `double`.

The shared list is `docs/number-forms.tsv`. It enables these input forms for
`rfft` and `rfftn`: `rfft_ratio`, `rfft_i64`, `rfftn_ratio` and `rfftn_i64`.
Both families have rounded complex outputs, as the Fourier kernel
uses sine and cosine. They return `rm_spectralcore_c64` values, not exact
fractions. No enabled function in the list has an exact fraction result.
The caller supplies a separate `double *work` and `size_t work_len` before
`detail`. It needs at least `x_len` items. A short buffer gives status 2.
All buffers follow the same pointer and overlap rules as the plain form.
The library does not allocate. An error leaves `out` unchanged; it can change
`work` and `scratch`.

This program shows each input form. The first output bin is 10 in each case.

```c
#include <stdio.h>
#include "ricemath_spectral_core.h"

int main(void)
{
    const double x[] = {1, 2, 3, 4};
    const float single[] = {1, 2, 3, 4};
    const int64_t integers[] = {1, 2, 3, 4};
    const rm_ratio ratios[] = {{1, 1}, {2, 1}, {3, 1}, {4, 1}};
    rm_spectralcore_c64 out[3], scratch[64];
    rm_spectralcore_c32 out32[3], scratch32[64];
    double work[4];
    if (rm_spectralcore_rfft(x, 4, 0, out, 3, scratch, 64, NULL) != 0) return 1;
    printf("double: %g\n", out[0].re);
    if (rm_spectralcore_rfft_f32(single, 4, 0, out32, 3, scratch32, 64, NULL) != 0) return 1;
    printf("float: %g\n", (double)out32[0].re);
    if (rm_spectralcore_rfft_ratio(ratios, 4, 0, out, 3, scratch, 64, work, 4, NULL) != 0) return 1;
    printf("ratio: %g\n", out[0].re);
    if (rm_spectralcore_rfft_i64(integers, 4, 0, out, 3, scratch, 64, work, 4, NULL) != 0) return 1;
    printf("integer: %g\n", out[0].re);
    return 0;
}
```

Output:

```text
double: 10
float: 10
ratio: 10
integer: 10
```

The list marks the other ratio and integer forms with `-`. They have no new
C forms. This includes `fftfreq`, `rfftfreq`, `real_transform`,
`inverse_real_transform`, `hartley`, `inverse_hartley`, `mdct`, `imdct`,
`walsh_hadamard`, and `inverse_walsh_hadamard`: the shared list does not yet
provide these forms. The complex or structured input of `dft_direct`, `fft`,
`irfft`, `fftn`, `irfftn`, `transform_axes`, `fft_batch`, and `polar` has no
ratio conversion in the list. A structure is not cast to an integer buffer.
The buffer sizes and shifts take no real input, so they need no new forms.
The existing `_f32` and `_u` names stay available.

## Functions

Scratch queries: `fft_scratch_len`, `real_scratch_len`,
`fftn_scratch_len`, `rfftn_scratch_len`, `irfftn_scratch_len`,
`transform_axes_scratch_len` and `fft_batch_scratch_len`.

Each row is a family: add `_f32` for `float`. Inputs come first, then outputs, then `detail`. `x_len` is the length of `x`, and so on.

| Function | Inputs | Result |
| --- | --- | --- |
| `dft_direct`, `dft_direct_u` | complex `x`, `direction`, `norm` | complex `out` of the same length (and `variance`) |
| `fft`, `fft_u` | complex `x`, `direction`, `norm`, `scratch` | complex `out` of the same length (and `variance`) |
| `rfft`, `rfft_u` | real `x`, `norm`, `scratch` | `n / 2 + 1` complex values (and `variance`) |
| `irfft`, `irfft_u` | `n / 2 + 1` complex values, `norm`, `scratch` | `n` real values (and `out_std_dev`); `n` is the length of `out` |
| `real_transform`, `inverse_real_transform`, `real_transform_u` | real `x`, `kind`, `norm`, `scratch` | real `out` of the same length (and `out_std_dev`) |
| `fftn`, `fftn_u` | complex `x`, `shape`, `axes` (`size_t` lists), `direction`, `norm`, `scratch` | complex `out` with the shape of `x` (and `variance`) |
| `rfftn`, `rfftn_u` | real `x`, `shape`, `axes` (`size_t` lists), `norm`, `scratch` (length from `rfftn_scratch_len`) | complex `out`: the last of `axes` keeps `n / 2 + 1` bins (and `variance`) |
| `irfftn`, `irfftn_u` | complex half spectrum `x`, `shape` of the real result, `axes`, `norm`, `scratch` (length from `irfftn_scratch_len`) | real `out` with the shape (and `out_std_dev`) |
| `hartley`, `inverse_hartley`, `hartley_u` | real `x`, `norm` | real `out` of the same length (and `out_std_dev`) |
| `mdct` | `2N` real `x`, `window` of `2N` values | `N` real values in `out` |
| `imdct` | `N` real `x`, `window` of `2N` values | `2N` real values in `out` |
| `walsh_hadamard`, `inverse_walsh_hadamard` | real `x` (length a power of two), `order`, `norm` | real `out` of the same length |
| `fftfreq` | `spacing` | `out_len` frequencies in cycles for each unit of spacing |
| `rfftfreq` | `n`, `spacing` | `n / 2 + 1` frequencies |
| `fftshift`, `ifftshift` | complex `x` (in place), `shape`, `axes` | `x` shifted |
| `transform_axes`, `transform_axes_u` | complex `x`, `shape`, `kinds`, `norm`, `scratch` | complex `out` with the shape of `x` (and `variance`) |
| `fft_batch`, `fft_batch_u` | complex `x`, `offsets` (row i is `x[offsets[i]..offsets[i+1]]`), `direction`, `norm`, `scratch` | complex `out` of the same length as `x` (and `variance`) |
| `polar` | complex `value`, `variance` (by value) | `rm_spectralcore_polar64` with `amplitude`, `amplitude_std_dev`, `phase`, `phase_std_dev` |
| `next_fast_len` (no `_f32`) | `n` | `*out`: the next product of 2, 3 and 5 |

The arguments of each function are in the header, in the order of the Rust signature, with a length after each slice. The real transforms use the unnormalised form of `scipy.fft`.

### Archives for a processor level

Each normal archive is built for the baseline processor. Use it unless you know your processor: it is recommended. Linux x86_64 and Windows x86_64 also have archives for a fixed level. Their names end with `-x86-64-v3` or `-x86-64-v4`. They are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit. Before packing, the fixtures are replayed on each one; the bits equal the baseline. A build machine with no v4 support builds the v4 archive, does not run it, and says so in the release text.

| Archive name ends with | Level | Use |
|---|---|---|
| the target (for example `-x86_64-unknown-linux-gnu`) | baseline | Normal. Recommended. |
| `-x86-64-v3` | x86-64-v3 | Processors with AVX2, BMI2 and FMA. |
| `-x86-64-v4` | x86-64-v4 | Processors with AVX-512 (F, BW, CD, DQ, VL). |

To see the level of a processor on Linux: `grep -o -w -E 'avx2|bmi2|avx512f|avx512bw|avx512cd|avx512dq|avx512vl' /proc/cpuinfo | sort -u`, or `ld.so --help | grep supported`. v3 needs `avx2` and `bmi2`. v4 also needs all five `avx512` names. On Windows, use a CPU tool that lists the instruction sets, such as `coreinfo`.

## Fixture results file

The program `wasm/examples/fixture_results.rs` runs each row of `tests/fixtures/values.tsv` with the Rust core. It prints one line for each row. Run it from the repository root:

`cargo run --offline --locked --quiet -p ricemath-spectral-core-wasm --example fixture_results`

Fields are separated by tabs. A line has eight fields: `R`, type, function number, `name:case`, arguments, results, status, detail.

- Type: `f64`, `f32`, or `text` for a function with text or integers only.
- Function number: the position of the function name in the sorted list of function names of the fixture file, from 0.
- `name:case`: the fixture file has no case names, so the case is the line number of the row.
- Arguments and results are lists with commas. A floating-point number is its bits as 16 (`f64`) or 8 (`f32`) hexadecimal digits. An integer is `i` and its decimal digits. A text is `t` and its UTF-8 bytes as hexadecimal digits. A complex number is two numbers. A slice is `n`, its length, then its elements. An empty list is `-`.
- Status: the C status number. 0 is success.
- Detail: the name of the detail field that the C function sets, or `-`.

The last line is `END` and a tab and the number of `R` lines. The program ends with a failure status when a result does not agree with its fixture value.

## Example

This program prints the output in the block that follows.

```c
/* The example of docs/c-api.md: a forward transform with uncertainties, then amplitude and phase. */
#include <stdio.h>

#include "ricemath_spectral_core.h"

int main(void)
{
    const rm_spectralcore_c64 x[4] = {{1.0, 0.0}, {2.0, 0.0}, {3.0, 0.0}, {4.0, 0.0}};
    const rm_spectralcore_c64 std_dev[1] = {{0.5, 0.5}};
    rm_spectralcore_c64 out[4];
    rm_spectralcore_variance64 variance[4];
    rm_spectralcore_c64 scratch[32];
    rm_spectralcore_polar64 polar;
    rm_spectralcore_detail detail;
    int32_t status;
    size_t i;

    if (rm_spectralcore_fft_scratch_len(4) > 32) {
        return 2;
    }
    status = rm_spectralcore_fft_u(x, 4, std_dev, 1, RM_SPECTRALCORE_FORWARD,
                                   RM_SPECTRALCORE_NORM_BACKWARD, out, 4, variance, 4, scratch, 32,
                                   &detail);
    if (status != RM_SPECTRALCORE_OK) {
        (void)printf("error %d: %s: %s\n", (int)status, detail.argument, detail.reason);
        return 1;
    }
    for (i = 0; i < 4; i++) {
        (void)printf("y[%u] = %.3f%+.3fi, variance %.3f %.3f %.3f\n", (unsigned)i, out[i].re,
                     out[i].im, variance[i].re, variance[i].im, variance[i].covariance);
    }
    status = rm_spectralcore_polar(out[1], variance[1], &polar, &detail);
    if (status != RM_SPECTRALCORE_OK) {
        (void)printf("error %d: %s: %s\n", (int)status, detail.argument, detail.reason);
        return 1;
    }
    (void)printf("amplitude %.3f +- %.3f, phase %.3f +- %.3f\n", polar.amplitude,
                 polar.amplitude_std_dev, polar.phase, polar.phase_std_dev);
    status = rm_spectralcore_fft(NULL, 4, 0, 0, out, 4, scratch, 32, &detail);
    (void)printf("status %d: %s: %s\n", (int)status, detail.argument, detail.reason);
    {
        /* One value check and one error check for each real-transform family. */
        const double r[4] = {1, 2, 3, 4};
        const double window[4] = {1, 1, 1, 1};
        const size_t shape[1] = {4};
        const size_t axes[1] = {0};
        double real_out[4] = {0};
        double lap[2] = {0};
        rm_spectralcore_c64 spec[3];
        rm_spectralcore_c64 rscratch[32];
        if (rm_spectralcore_rfftn_scratch_len(shape, 1, axes, 1) > 32 ||
            rm_spectralcore_irfftn_scratch_len(shape, 1, axes, 1) > 32) {
            return 2;
        }
        if (rm_spectralcore_rfftn(r, 4, shape, 1, axes, 1, 0, spec, 3, rscratch, 32, &detail) !=
                RM_SPECTRALCORE_OK || spec[0].re != 10.0 ||
            rm_spectralcore_rfftn(r, 4, shape, 1, axes, 1, 0, spec, 2, rscratch, 32, &detail) ==
                RM_SPECTRALCORE_OK) {
            return 3;
        }
        if (rm_spectralcore_irfftn(spec, 3, shape, 1, axes, 1, 0, real_out, 4, rscratch, 32,
                                   &detail) != RM_SPECTRALCORE_OK ||
            real_out[2] < 2.999999 || real_out[2] > 3.000001 ||
            rm_spectralcore_irfftn(spec, 3, shape, 1, axes, 1, 0, real_out, 3, rscratch, 32,
                                   &detail) == RM_SPECTRALCORE_OK) {
            return 4;
        }
        if (rm_spectralcore_hartley(r, 4, 0, real_out, 4, &detail) != RM_SPECTRALCORE_OK ||
            real_out[0] != 10.0 ||
            rm_spectralcore_hartley(r, 4, 0, real_out, 3, &detail) == RM_SPECTRALCORE_OK) {
            return 5;
        }
        if (rm_spectralcore_mdct(r, 4, window, 4, lap, 2, &detail) != RM_SPECTRALCORE_OK ||
            rm_spectralcore_mdct(r, 4, window, 4, lap, 1, &detail) == RM_SPECTRALCORE_OK) {
            return 6;
        }
        if (rm_spectralcore_walsh_hadamard(r, 4, 0, 0, real_out, 4, &detail) !=
                RM_SPECTRALCORE_OK || real_out[0] != 10.0 ||
            rm_spectralcore_walsh_hadamard(r, 3, 0, 0, real_out, 3, &detail) ==
                RM_SPECTRALCORE_OK) {
            return 7;
        }
    }
    return 0;
}
```

Output:

```text
y[0] = 10.000+0.000i, variance 1.000 1.000 0.000
y[1] = -2.000+2.000i, variance 1.000 1.000 0.000
y[2] = -2.000+0.000i, variance 1.000 1.000 0.000
y[3] = -2.000-2.000i, variance 1.000 1.000 0.000
amplitude 2.828 +- 1.000, phase 2.356 +- 0.354
status 4: x: pointer is null
```

### Forms with uncertainty that are not in C yet

| Rust function | reason |
|---|---|
| `mdct_u` | not exported; the C form comes with its own task |
| `imdct_u` | not exported; the C form comes with its own task |
| `walsh_hadamard_u` | not exported; the C form comes with its own task |
| `inverse_walsh_hadamard_u` | not exported; the C form comes with its own task |

## Release notes

- 0.1.0: first version. It has every function of the C library. See [CHANGELOG.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/CHANGELOG.md).

## Technical notes

`tools/gen_capi.py` writes the header from the exports. The gate fails when the committed header differs.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
