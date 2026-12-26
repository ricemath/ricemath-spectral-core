# Excel add-in

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/pages/under-construction.md#vb)

The Excel add-in gives the functions of this library as Excel custom functions.
It uses Office.js and the WebAssembly package of this repository.
All functions use double precision.
The namespace is `SPECTRALCORE`.

## Status

Nothing is published. The add-in is not in AppSource and not on npm.
The XLL chain follows in a later step.

## Functions

Each function has the Excel name `SPECTRALCORE.<ID>`.
A range argument is a block of cells, row by row.
A complex sample is a pair of cells: real part, imaginary part.
A function that gives a range spills into the cells below and to the right.
Choice arguments are whole numbers: direction 0 is forward and 1 is inverse;
norm 0 is backward, 1 is ortho and 2 is forward.

| Excel name | Arguments | Result | Rust function |
| --- | --- | --- | --- |
| `SPECTRALCORE.POLAR` | `value` (The value as 2 cells: real part, imaginary part.); `variance` (3 cells: variance of the real part, variance of the imaginary part, covariance.) | a range | `polar` |
| `SPECTRALCORE.DFT_DIRECT` | `x` (The samples as a range of pairs: real part, imaginary part.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `dft_direct` |
| `SPECTRALCORE.DFT_DIRECT_U` | `x` (The samples as a range of pairs: real part, imaginary part.); `stdDev` (One standard uncertainty for all samples, or one for each value of x.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `dft_direct_u` |
| `SPECTRALCORE.NEXT_FAST_LEN` | `n` (The length, a whole number of 1 or more.) | one number | `next_fast_len` |
| `SPECTRALCORE.FFT` | `x` (The samples as a range of pairs: real part, imaginary part.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `fft` |
| `SPECTRALCORE.FFT_U` | `x` (The samples as a range of pairs: real part, imaginary part.); `stdDev` (One standard uncertainty for all samples, or one for each value of x.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `fft_u` |
| `SPECTRALCORE.RFFT` | `x` (The real samples.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `rfft` |
| `SPECTRALCORE.RFFT_U` | `x` (The real samples.); `stdDev` (One standard uncertainty for all samples, or one for each sample.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `rfft_u` |
| `SPECTRALCORE.IRFFT` | `x` (The spectrum as a range of pairs: real part, imaginary part.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `irfft` |
| `SPECTRALCORE.IRFFT_U` | `x` (The spectrum as a range of pairs: real part, imaginary part.); `stdDev` (One standard uncertainty for all values, or one for each value of x.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `irfft_u` |
| `SPECTRALCORE.FFTN` | `x` (The samples as a range of pairs: real part, imaginary part; first axis slowest.); `shape` (The size of each axis.); `axes` (The axes to transform, counted from 0.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `fftn` |
| `SPECTRALCORE.FFTN_U` | `x` (The samples as a range of pairs: real part, imaginary part; first axis slowest.); `stdDev` (One standard uncertainty for all values, or one for each value of x.); `shape` (The size of each axis.); `axes` (The axes to transform, counted from 0.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `fftn_u` |
| `SPECTRALCORE.FFTFREQ` | `n` (The number of samples, a whole number of 1 or more.); `spacing` (The distance between samples, more than 0.) | a range | `fftfreq` |
| `SPECTRALCORE.RFFTFREQ` | `n` (The number of samples, a whole number of 1 or more.); `spacing` (The distance between samples, more than 0.) | a range | `rfftfreq` |
| `SPECTRALCORE.FFTSHIFT` | `x` (The values as a range of pairs: real part, imaginary part; first axis slowest.); `shape` (The size of each axis.); `axes` (The axes to shift, counted from 0.) | a range | `fftshift` |
| `SPECTRALCORE.IFFTSHIFT` | `x` (The values as a range of pairs: real part, imaginary part; first axis slowest.); `shape` (The size of each axis.); `axes` (The axes to shift, counted from 0.) | a range | `ifftshift` |
| `SPECTRALCORE.REAL_TRANSFORM` | `x` (The real samples.); `kind` (0 to 3 for DCT 1 to 4, 4 to 7 for DST 1 to 4, 8 to 11 for DCT 5 to 8, 12 to 15 for DST 5 to 8.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `real_transform` |
| `SPECTRALCORE.INVERSE_REAL_TRANSFORM` | `x` (The real values.); `kind` (0 to 3 for DCT 1 to 4, 4 to 7 for DST 1 to 4, 8 to 11 for DCT 5 to 8, 12 to 15 for DST 5 to 8.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `inverse_real_transform` |
| `SPECTRALCORE.REAL_TRANSFORM_U` | `x` (The real samples.); `stdDev` (One standard uncertainty for all samples, or one for each sample.); `kind` (0 to 3 for DCT 1 to 4, 4 to 7 for DST 1 to 4, 8 to 11 for DCT 5 to 8, 12 to 15 for DST 5 to 8.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `real_transform_u` |
| `SPECTRALCORE.TRANSFORM_AXES` | `x` (The samples as a range of pairs: real part, imaginary part; first axis slowest.); `shape` (The size of each axis.); `kinds` (One kind for each axis: 0 none, 1 fft, 2 ifft, 3 to 6 DCT 1 to 4, 7 to 10 DST 1 to 4.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `transform_axes` |
| `SPECTRALCORE.TRANSFORM_AXES_U` | `x` (The samples as a range of pairs: real part, imaginary part; first axis slowest.); `stdDev` (One standard uncertainty for all values, or one for each value of x.); `shape` (The size of each axis.); `kinds` (One kind for each axis: 0 none, 1 fft, 2 ifft, 3 to 6 DCT 1 to 4, 7 to 10 DST 1 to 4.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `transform_axes_u` |
| `SPECTRALCORE.FFT_BATCH` | `x` (The samples as a range of pairs: real part, imaginary part.); `offsets` (The start of each run, in samples, and the end of the last run.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `fft_batch` |
| `SPECTRALCORE.FFT_BATCH_U` | `x` (The samples as a range of pairs: real part, imaginary part.); `stdDev` (One standard uncertainty for all values, or one for each value of x.); `offsets` (The start of each run, in samples, and the end of the last run.); `direction` (0 for forward, 1 for inverse.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `fft_batch_u` |
| `SPECTRALCORE.RFFTN` | `x` (The real samples; first axis slowest.); `shape` (The size of each axis.); `axes` (The axes to transform, counted from 0.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `rfftn` |
| `SPECTRALCORE.RFFTN_U` | `x` (The real samples; first axis slowest.); `stdDev` (One standard uncertainty for all samples, or one for each sample.); `shape` (The size of each axis.); `axes` (The axes to transform, counted from 0.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `rfftn` |
| `SPECTRALCORE.IRFFTN` | `x` (The half spectrum as a range of pairs: real part, imaginary part.); `shape` (The size of each axis of the real result.); `axes` (The axes to transform, counted from 0.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `irfftn` |
| `SPECTRALCORE.IRFFTN_U` | `x` (The half spectrum as a range of pairs: real part, imaginary part.); `stdDev` (One standard uncertainty for all values, or one for each value of x.); `shape` (The size of each axis of the real result.); `axes` (The axes to transform, counted from 0.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `irfftn` |
| `SPECTRALCORE.HARTLEY` | `x` (The real samples.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `hartley` |
| `SPECTRALCORE.INVERSE_HARTLEY` | `x` (The real values.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `inverse_hartley` |
| `SPECTRALCORE.HARTLEY_U` | `x` (The real samples.); `stdDev` (One standard uncertainty for all samples, or one for each sample.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `hartley` |
| `SPECTRALCORE.MDCT` | `x` (The 2N real samples.); `window` (The 2N window values.) | a range | `mdct` |
| `SPECTRALCORE.IMDCT` | `x` (The N real values.); `window` (The 2N window values.) | a range | `imdct` |
| `SPECTRALCORE.WALSH_HADAMARD` | `x` (The real samples.); `order` (0 for natural order, 1 for sequency order.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `walsh_hadamard` |
| `SPECTRALCORE.INVERSE_WALSH_HADAMARD` | `x` (The real values.); `order` (0 for natural order, 1 for sequency order.); `norm` (0 for backward, 1 for ortho, 2 for forward scaling.) | a range | `inverse_walsh_hadamard` |

### New transforms

`RFFTN` and `IRFFTN` transform a real array along chosen axes. The last axis in `axes` keeps n/2 + 1 values, so `RFFTN` gives a half spectrum of pairs.
For `IRFFTN`, `shape` is the shape of the real result.
`HARTLEY` gives the sum of x[j] times (cos + sin) of 2 pi j k / n. `MDCT` turns 2N samples into N values, and `IMDCT` turns N values into 2N windowed samples.
`WALSH_HADAMARD` needs a count that is a power of 2; `order` is 0 for natural and 1 for sequency.
`REAL_TRANSFORM` and `INVERSE_REAL_TRANSFORM` take kinds 8 to 15 for DCT 5 to 8 and DST 5 to 8. `TRANSFORM_AXES` keeps kinds 0 to 10.
The units of an output are the units of the samples. A `_u` function adds the uncertainty columns, as the other `_u` functions do.
Invalid input gives `#NUM!` with the name of the input: an empty range, a count that is not a power of 2, an axis outside the shape, an odd `MDCT` count, or a wrong window length.

Example: with the cells A1:A4 holding 1, 0, 0, 0, the formula `=SPECTRALCORE.HARTLEY(A1:A4, 0)` gives 1, 1, 1, 1. With four ones, `=SPECTRALCORE.WALSH_HADAMARD(A1:A4, 0, 0)` gives 4, 0, 0, 0. The test file `excel/tests/new.test.ts` checks both.

A cell cannot call the scratch-length functions `rfftn_scratch_len` and `irfftn_scratch_len`: the add-in makes the scratch memory itself, so a cell has nothing to size.
The shared fixture file has no row for these functions, so the replay test checks them against the definitions and against the wrapper.

## Errors

The add-in gives three Excel errors.

| Excel error | Cause |
| --- | --- |
| `#NUM!` | An input is not valid: a value is not a finite number, a whole number is out of range, or a choice is not known. |
| `#N/A` | The function has no value for the input. |
| `#VALUE!` | The size of an input does not fit, for example the number of cells is not the size that the shape names. |

The hover message of the error names the input and the reason.
For example: `#NUM!: n: must be at least 1`.

## How it works

A shared runtime page (`excel/src/functions.html`) loads the wasm module once.
It then links every custom function to its name.
The file `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`.
Do not edit it by hand.
The functions have no mathematics: each one checks its inputs and calls the wasm wrapper.
The wrapper calls the Rust code of this library.

## Build and sideload

These are owner steps. The gate does not run them.

1. Build the add-in: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose the manifest.
4. Type a formula, for example `=SPECTRALCORE.NEXT_FAST_LEN(1001)`.

The URLs in the manifest are placeholders.
Change them before you serve the add-in from a real host.
The online check `office-addin-manifest validate` is an owner check.

## Lint and tests

The gate (`tools/gate.sh`) runs these Excel steps:
`functions.json` check, `tsc --strict`, `eslint` with `typescript-eslint`, `prettier --check`,
the manifest check, the tests under Node, and the add-in build.
The tests are in `excel/tests/`. They need no Excel.

The gate does not install tools. Install them once on the host:

```text
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

Write a lint exception only in this form:

```text
// eslint-disable-next-line <rule> -- <reason>
```

## Example

The example loads the wasm module from its first argument, sets the engine
and prints what an Excel user sees. Values have 12 significant digits.
The last two formulas give errors.

<!-- expected output of excel/examples/example.ts -->

```text
=SPECTRALCORE.NEXT_FAST_LEN(1001)
  1024.00000000
=SPECTRALCORE.POLAR(A1:B1, C1:E1)
  5.00000000000  0.138852439662  0.927295218002  0.0207074865689
=SPECTRALCORE.FFTFREQ(5, 0.1)
  0.00000000000
  2.00000000000
  4.00000000000
  -4.00000000000
  -2.00000000000
=SPECTRALCORE.RFFT(A1:A4, 0)
  10.0000000000  0.00000000000
  -2.00000000000  2.00000000000
  -2.00000000000  0.00000000000
=SPECTRALCORE.NEXT_FAST_LEN(0)
  #NUM!: n: must be at least 1
=SPECTRALCORE.FFTN(A1:B3, C1:C2, D1:D2, 0, 0)
  #VALUE!: x: length 3, expected 4
```

The source is `excel/examples/example.ts`:

```ts
import { readFileSync } from "node:fs";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import { FFTFREQ, FFTN, NEXT_FAST_LEN, POLAR, RFFT } from "../src/functions.ts";

function show(value: number): string {
  return value.toPrecision(12);
}

function line(formula: string, run: () => number[][]): string {
  try {
    const rows = run().map((row) => row.map(show).join("  "));
    return `${formula}\n  ${rows.join("\n  ")}`;
  } catch (e: unknown) {
    const message = e instanceof Error ? e.message : String(e);
    return `${formula}\n  ${message}`;
  }
}

/** Runs the example with the wasm module at `path` and gives the table as text. */
export async function table(path: string): Promise<string> {
  await wrapper.init(readFileSync(path));
  setEngine({ f64: wrapper });
  const lines = [
    line("=SPECTRALCORE.NEXT_FAST_LEN(1001)", () => [[NEXT_FAST_LEN(1001)]]),
    line("=SPECTRALCORE.POLAR(A1:B1, C1:E1)", () => POLAR([[3, 4]], [[0.01, 0.02, 0.003]])),
    line("=SPECTRALCORE.FFTFREQ(5, 0.1)", () => FFTFREQ(5, 0.1)),
    line("=SPECTRALCORE.RFFT(A1:A4, 0)", () => RFFT([[1], [2], [3], [4]], 0)),
    line("=SPECTRALCORE.NEXT_FAST_LEN(0)", () => [[NEXT_FAST_LEN(0)]]),
    line("=SPECTRALCORE.FFTN(A1:B3, C1:C2, D1:D2, 0, 0)", () =>
      FFTN(
        [
          [1, 0],
          [2, 0],
          [3, 0],
        ],
        [[2], [2]],
        [[0], [1]],
        0,
        0,
      ),
    ),
  ];
  return lines.join("\n");
}

if (process.argv[1] === import.meta.filename) {
  const path = process.argv[2];
  if (path === undefined) {
    throw new Error("usage: node example.ts <wasm file>");
  }
  console.log(await table(path));
}
```

## Release notes

- 0.1.0: first version. It has every function of the C library. See [CHANGELOG.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
