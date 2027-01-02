# @ricemath/spectral-core

**Languages:** [Rust](https://github.com/ricemath/ricemath-spectral-core/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-spectral-core/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-spectral-core/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-spectral-core/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-spectral-core/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-spectral-core/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-spectral-core/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-spectral-core/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-spectral-core/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-spectral-core/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-spectral-core/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-spectral-core/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-spectral-core/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-spectral-core/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-spectral-core/blob/main/blood/README.md)

Fourier, cosine and sine transforms for JavaScript and TypeScript, with exact output uncertainties. It runs in web pages and in Node. The code is the Rust crate `ricemath-spectral-core`, built for WebAssembly without `wasm-bindgen`. The results have the same bits as the Rust results.

## What it does

- Complex Fourier transforms of any length (`fft`, `dftDirect`), real transforms (`rfft`, `irfft`).
- Cosine and sine transforms of types I to VIII (`realTransform`, `inverseRealTransform`).
- Real transforms of an N-d array (`rfftn`, `irfftn`), the Hartley transform, the MDCT and the Walsh-Hadamard transform.
- Transforms along chosen axes of an N-d array (`fftn`), a different transform on each axis (`transformAxes`), and rows of unequal length (`fftBatch`).
- Frequency lists, shifts, `nextFastLen` and `polar`.
- Exact standard uncertainties: give `stdDev` and the function also returns the uncertainty of each output.

## Install

```sh
npm install @ricemath/spectral-core
```

If the registry does not have this version, build it from the source:

The package has an ES module, a `.d.ts` file and the file `spectral_core.wasm`. Call `init` once before any other function.

- In a browser: `await init()`. It loads `spectral_core.wasm` from the place of the module. You can give a URL, a `Response`, bytes or a `WebAssembly.Module`.
- In Node: `await init(readFileSync(new URL(import.meta.resolve('@ricemath/spectral-core/spectral_core.wasm'))))`.

## Example

```js
import { readFileSync } from 'node:fs';
import { init, fft, SpectralError } from '@ricemath/spectral-core';

await init(readFileSync(new URL(import.meta.resolve('@ricemath/spectral-core/spectral_core.wasm'))));
const r = fft([1, 0, 2, 0, 3, 0, 4, 0], { stdDev: 0.5 });
console.log(r.value);
console.log(r.variance);
try {
  fft([1, 0, 2, 0], { stdDev: [-1, 0.5] });
} catch (e) {
  console.log(e instanceof SpectralError, e.kind, e.argument, e.reason);
}
```

Output (the exact print of Node can differ in layout):

```text
Float64Array(8) [ 10, 0, -2, 2, -2, 0, -2, -2 ]
Float64Array(12) [ 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0 ]
true invalid-input stdDev must be finite and not negative
```

The four samples are the complex numbers 1, 2, 3 and 4. `value` has the pairs (real, imaginary) of the four outputs. `variance` has three numbers for each output: the variance of the real part, the variance of the imaginary part and their covariance.

## Values

- Real samples are `number[]` or a typed array. Complex samples are one flat array of pairs (real, imaginary).
- Results are `Float64Array`.
- A size, a shape or an axis is a `number` or a `bigint`. The largest size is 2^32 - 1, the limit of the 32-bit module.
- Text is `string`: `direction` is `'forward'` or `'inverse'`; `norm` is `'backward'`, `'ortho'` or `'forward'`; a real `kind` is `'dct1'` to `'dct8'` or `'dst1'` to `'dst8'`; `order` is `'natural'` or `'sequency'`.
- Memory of the module is given back after each call, also after an error.

## Number types

The plain functions take `number` samples and return `Float64Array` values.
Add `F32` to a name for single precision. This form applies `Math.fround`
to each real input and to each real output. Array results are `Float32Array`.
Sizes, axes and text choices stay the same. Uncertainty arrays and windows
are real inputs too. A non-finite input or an f32 overflow throws `SpectralError`.
The calculation uses the plain function after input rounding.

`rfftRatio` and `rfftnRatio` take arrays of `bigint`, `{ num, den }`, or both.
The parts of a ratio must be `bigint`. Each integer or part must fit a signed
64-bit integer. A denominator of zero is an error. A bare integer must fit
exactly in a JavaScript `number`; for example, `2n ** 53n + 1n` is refused.
A ratio is rounded once to a `number`, with ties to even. These transforms
have rounded results, so they return `Float64Array`, with real and imaginary
parts in pairs. No current form has an exact ratio result. `Ratio` is the
exported type `{ num: bigint; den: bigint }`.

Node example:

```js
import { readFileSync } from 'node:fs';
import { init, rfft, rfftF32, rfftRatio } from '@ricemath/spectral-core';
await init(readFileSync(new URL(import.meta.resolve('@ricemath/spectral-core/spectral_core.wasm'))));
console.log(Array.from(rfft([1, 2])));
console.log(Array.from(rfftF32([1, 2])));
console.log(Array.from(rfftRatio([1n, 2n])));
console.log(Array.from(rfftRatio([1n, { num: 4n, den: 2n }])));
```

Output:

```text
[ 3, 0, -1, 0 ]
[ 3, 0, -1, 0 ]
[ 3, 0, -1, 0 ]
[ 3, 0, -1, 0 ]
```

Only `rfft` and `rfftn` have integer and ratio forms in the
[shared list](../../docs/number-forms.tsv). The other real-valued functions
have no such form in that list. Some need conversion of complex structures;
others have no enabled ratio binding. `fftshift`, `ifftshift` and `nextFastLen`
have no real-number form in the list. Scratch-size helpers are internal to
this package. No listed form is omitted for an array or structure: JavaScript
prepares the buffers that the present binding takes. The core library does
not allocate them.

The generator reads that list. Run `python3 -I tools/gen_wasm_number_forms.py`
after a list change. Its `--check` mode and the number-form tests run in the gate.

## Uncertainty

Give `stdDev` as an option. It holds one standard uncertainty for each sample, in the unit of the sample, or one number for all samples. For complex samples it holds a pair (real, imaginary) for each sample. Each value must be finite and not negative. The errors of two samples are independent.

For a complex output, `variance` has the variance of the real part, the variance of the imaginary part and the covariance, in this order, for each output. For a real output, `stdDev` has the standard uncertainty. The transforms are linear, so the variances are exact. The value has the same bits as the call without `stdDev`; a `stdDev` of zeros gives an uncertainty of zero.

## Errors

A call that Rust rejects throws `SpectralError`. It has `kind` (`'invalid-input'`, `'length'`, `'overflow'`, `'null-pointer'` or `'internal'`), `argument` (the name of the argument in camelCase, for example `stdDev`) and `reason`. The message is `argument: reason`.

## Functions

`rfftn(x, o)` transforms real N-d samples to a half spectrum.
`irfftn(x, o)` gives the real inverse. Both use `shape`, `axes`, `norm`
and optional `stdDev`. The last axis in `axes` is the real axis.


Complex input `x` is a flat array of pairs. Each function takes options as the second argument.

| Function | Options | Result |
| --- | --- | --- |
| `init(source?)` | | loads the module |
| `dftDirect(x, o)` | `direction`, `norm`, `stdDev` | direct sum, same length as `x` |
| `fft(x, o)` | `direction`, `norm`, `stdDev` | any length, same length as `x` |
| `rfft(x, o)` | `norm`, `stdDev` | `floor(n / 2) + 1` complex values |
| `irfft(x, o)` | `norm`, `n`, `stdDev` | `n` real values; `n` is `2 * (m - 1)` by default |
| `realTransform(x, o)` | `kind`, `norm`, `stdDev` | real values, same length |
| `inverseRealTransform(x, o)` | `kind`, `norm` | real values, same length |
| `rfftn(x, o)` | `shape`, `axes`, `norm`, `stdDev` | complex values; the last of `axes` keeps `floor(n / 2) + 1` bins. `rfftn([1, 2, 3, 4], { shape: [2, 2], axes: [0, 1] })` gives `[10, 0, -2, 0, -4, 0, 0, 0]` |
| `irfftn(x, o)` | `shape`, `axes`, `norm`, `stdDev` | real values with the shape of the result |
| `hartley(x, o)`, `inverseHartley(x, o)` | `norm`, `stdDev` (`hartley` only) | real values, same length. `hartley([1, 2, 3, 4])` gives `[10, -4, -2, 0]` |
| `mdct(x, o)`, `imdct(x, o)` | `window` | `N` values from `2N`, or `2N` values from `N` |
| `walshHadamard(x, o)`, `inverseWalshHadamard(x, o)` | `order`, `norm` | real values, same length. `walshHadamard([1, 2, 3, 4])` gives `[10, -2, -4, 0]` |
| `fftn(x, o)` | `shape`, `axes`, `direction`, `norm`, `stdDev` | the shape of `x` |
| `transformAxes(x, o)` | `shape`, `kinds`, `norm`, `stdDev` | the shape of `x`; `kinds` has `'none'`, `'fft'`, `'ifft'`, `'dct1'`.. or `'dst1'`.. for each axis |
| `fftBatch(x, o)` | `offsets`, `direction`, `norm`, `stdDev` | row i is `x[offsets[i]..offsets[i + 1]]` in complex values |
| `fftfreq(n, spacing)` | | `n` frequencies |
| `rfftfreq(n, spacing)` | | `floor(n / 2) + 1` frequencies |
| `fftshift(x, o)`, `ifftshift(x, o)` | `shape`, `axes` | a shifted copy |
| `nextFastLen(n)` | | the next product of 2, 3 and 5 |
| `polar(value, variance)` | | `{ amplitude, amplitudeStdDev, phase, phaseStdDev }`; throws when the value is zero within its uncertainty |
| `memoryBytes()` | | size of the module memory; it does not grow from call to call |

The real transforms use the unnormalised form of `scipy.fft`. Arrays use C order.

## Release notes

- 0.1.0: first version. It has every function of the C library. See [CHANGELOG.md](https://github.com/ricemath/ricemath-spectral-core/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-spectral-core/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
