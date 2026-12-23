import { call, engine, invalidInput } from "./engine.ts";

/** A range of cells, row by row. */
export type Range = number[][];

const DIRECTIONS = ["forward", "inverse"] as const;
const NORMS = ["backward", "ortho", "forward"] as const;

function flat(name: string, r: Range): number[] {
  const out: number[] = [];
  for (const row of r) {
    for (const v of row) {
      if (typeof v !== "number" || !Number.isFinite(v)) {
        invalidInput(name, "must hold finite numbers");
      }
      out.push(v);
    }
  }
  return out;
}

function pick<T extends string>(name: string, table: readonly T[], v: number): T {
  const item = Number.isInteger(v) ? table[v] : undefined;
  if (item === undefined) {
    return invalidInput(name, `must be a whole number from 0 to ${String(table.length - 1)}`);
  }
  return item;
}

function pairs(values: Float64Array, width: number, extra?: Float64Array): number[][] {
  const rows: number[][] = [];
  for (let i = 0; i + width <= values.length; i += width) {
    rows.push(Array.from(values.subarray(i, i + width)));
  }
  if (extra !== undefined) {
    rows.forEach((row, k) => {
      row.push(...Array.from(extra.subarray(3 * k, 3 * k + 3)));
    });
  }
  return rows;
}

/**
 * Amplitude and phase of a complex value, with their standard uncertainties.
 * @customfunction POLAR
 * @param value The value as 2 cells: real part, imaginary part.
 * @param variance 3 cells: variance of the real part, variance of the imaginary part, covariance.
 * @returns One row: amplitude, amplitude std dev, phase in radian, phase std dev in radian.
 */
export function POLAR(value: Range, variance: Range): number[][] {
  const r = call(() => engine().f64.polar(flat("value", value), flat("variance", variance)));
  return [[r.amplitude, r.amplitudeStdDev, r.phase, r.phaseStdDev]];
}

/**
 * Direct discrete Fourier transform of complex samples.
 * @customfunction DFT_DIRECT
 * @param x The samples as a range of pairs: real part, imaginary part.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real part, imaginary part.
 */
export function DFT_DIRECT(x: Range, direction: number, norm: number): number[][] {
  const d = pick("direction", DIRECTIONS, direction);
  const n = pick("norm", NORMS, norm);
  const out = call(() => engine().f64.dftDirect(flat("x", x), { direction: d, norm: n }));
  return pairs(out, 2);
}

/**
 * Direct discrete Fourier transform with the exact output variances.
 * @customfunction DFT_DIRECT_U
 * @param x The samples as a range of pairs: real part, imaginary part.
 * @param stdDev One standard uncertainty for all samples, or one for each value of x.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function DFT_DIRECT_U(x: Range, stdDev: Range, direction: number, norm: number): number[][] {
  const d = pick("direction", DIRECTIONS, direction);
  const n = pick("norm", NORMS, norm);
  const sd = flat("stdDev", stdDev);
  const r = call(() =>
    engine().f64.dftDirect(flat("x", x), {
      direction: d,
      norm: n,
      stdDev: sd.length === 1 ? (sd[0] ?? 0) : sd,
    }),
  );
  return pairs(r.value, 2, r.variance);
}

const CORE_KINDS = ["dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"] as const;
const REAL_KINDS = [
  ...CORE_KINDS,
  "dct5",
  "dct6",
  "dct7",
  "dct8",
  "dst5",
  "dst6",
  "dst7",
  "dst8",
] as const;
const AXIS_KINDS = ["none", "fft", "ifft", ...CORE_KINDS] as const;

/** A whole number from 0 to 2^53, checked before the call. */
function whole(name: string, v: number): number {
  if (typeof v !== "number" || !Number.isInteger(v) || v < 0 || v > Number.MAX_SAFE_INTEGER) {
    invalidInput(name, "must be a whole number from 0 to 2^53");
  }
  return v;
}

function ints(name: string, r: Range): number[] {
  return flat(name, r).map((v) => whole(name, v));
}

function stdDevOf(r: Range): number | number[] {
  const sd = flat("stdDev", r);
  return sd.length === 1 ? (sd[0] ?? 0) : sd;
}

function column(values: Float64Array): number[][] {
  return Array.from(values, (v) => [v]);
}

function realRows(r: { value: Float64Array; stdDev: Float64Array }): number[][] {
  return Array.from(r.value, (v, k) => [v, r.stdDev[k] ?? 0]);
}

/**
 * The next length at least n that is a product of 2, 3 and 5.
 * @customfunction NEXT_FAST_LEN
 * @param n The length, a whole number of 1 or more.
 * @returns The fast length, a whole number.
 */
export function NEXT_FAST_LEN(n: number): number {
  return call(() => engine().f64.nextFastLen(whole("n", n)));
}

/**
 * Fast Fourier transform of complex samples of any length.
 * @customfunction FFT
 * @param x The samples as a range of pairs: real part, imaginary part.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real part, imaginary part.
 */
export function FFT(x: Range, direction: number, norm: number): number[][] {
  const o = {
    direction: pick("direction", DIRECTIONS, direction),
    norm: pick("norm", NORMS, norm),
  };
  return pairs(
    call(() => engine().f64.fft(flat("x", x), o)),
    2,
  );
}

/**
 * Fast Fourier transform with the exact output variances.
 * @customfunction FFT_U
 * @param x The samples as a range of pairs: real part, imaginary part.
 * @param stdDev One standard uncertainty for all samples, or one for each value of x.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function FFT_U(x: Range, stdDev: Range, direction: number, norm: number): number[][] {
  const d = pick("direction", DIRECTIONS, direction);
  const n = pick("norm", NORMS, norm);
  const sd = stdDevOf(stdDev);
  const r = call(() => engine().f64.fft(flat("x", x), { direction: d, norm: n, stdDev: sd }));
  return pairs(r.value, 2, r.variance);
}

/**
 * Fourier transform of real samples; it gives the first n/2 + 1 outputs.
 * @customfunction RFFT
 * @param x The real samples.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real part, imaginary part.
 */
export function RFFT(x: Range, norm: number): number[][] {
  const o = { norm: pick("norm", NORMS, norm) };
  return pairs(
    call(() => engine().f64.rfft(flat("x", x), o)),
    2,
  );
}

/**
 * Fourier transform of real samples with the exact output variances.
 * @customfunction RFFT_U
 * @param x The real samples.
 * @param stdDev One standard uncertainty for all samples, or one for each sample.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function RFFT_U(x: Range, stdDev: Range, norm: number): number[][] {
  const n = pick("norm", NORMS, norm);
  const sd = stdDevOf(stdDev);
  const r = call(() => engine().f64.rfft(flat("x", x), { norm: n, stdDev: sd }));
  return pairs(r.value, 2, r.variance);
}

/**
 * Inverse of the real Fourier transform: real samples from the first n/2 + 1 outputs.
 * @customfunction IRFFT
 * @param x The spectrum as a range of pairs: real part, imaginary part.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each real sample.
 */
export function IRFFT(x: Range, norm: number): number[][] {
  const o = { norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.irfft(flat("x", x), o)));
}

/**
 * Inverse of the real Fourier transform with the standard uncertainty of each sample.
 * @customfunction IRFFT_U
 * @param x The spectrum as a range of pairs: real part, imaginary part.
 * @param stdDev One standard uncertainty for all values, or one for each value of x.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each real sample: value, standard uncertainty.
 */
export function IRFFT_U(x: Range, stdDev: Range, norm: number): number[][] {
  const n = pick("norm", NORMS, norm);
  const sd = stdDevOf(stdDev);
  return realRows(call(() => engine().f64.irfft(flat("x", x), { norm: n, stdDev: sd })));
}

/**
 * Fourier transform along chosen axes of an array of complex samples.
 * @customfunction FFTN
 * @param x The samples as a range of pairs: real part, imaginary part; first axis slowest.
 * @param shape The size of each axis.
 * @param axes The axes to transform, counted from 0.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real part, imaginary part.
 */
export function FFTN(
  x: Range,
  shape: Range,
  axes: Range,
  direction: number,
  norm: number,
): number[][] {
  const o = {
    shape: ints("shape", shape),
    axes: ints("axes", axes),
    direction: pick("direction", DIRECTIONS, direction),
    norm: pick("norm", NORMS, norm),
  };
  return pairs(
    call(() => engine().f64.fftn(flat("x", x), o)),
    2,
  );
}

/**
 * Fourier transform along chosen axes with the exact output variances.
 * @customfunction FFTN_U
 * @param x The samples as a range of pairs: real part, imaginary part; first axis slowest.
 * @param stdDev One standard uncertainty for all values, or one for each value of x.
 * @param shape The size of each axis.
 * @param axes The axes to transform, counted from 0.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function FFTN_U(
  x: Range,
  stdDev: Range,
  shape: Range,
  axes: Range,
  direction: number,
  norm: number,
): number[][] {
  const o = {
    shape: ints("shape", shape),
    axes: ints("axes", axes),
    direction: pick("direction", DIRECTIONS, direction),
    norm: pick("norm", NORMS, norm),
    stdDev: stdDevOf(stdDev),
  };
  const r = call(() => engine().f64.fftn(flat("x", x), o));
  return pairs(r.value, 2, r.variance);
}

/**
 * The frequencies of a Fourier transform of n samples, in cycles for each unit of spacing.
 * @customfunction FFTFREQ
 * @param n The number of samples, a whole number of 1 or more.
 * @param spacing The distance between samples, more than 0.
 * @returns One row for each frequency.
 */
export function FFTFREQ(n: number, spacing: number): number[][] {
  return column(call(() => engine().f64.fftfreq(whole("n", n), spacing)));
}

/**
 * The frequencies of a real Fourier transform of n samples: n/2 + 1 values.
 * @customfunction RFFTFREQ
 * @param n The number of samples, a whole number of 1 or more.
 * @param spacing The distance between samples, more than 0.
 * @returns One row for each frequency.
 */
export function RFFTFREQ(n: number, spacing: number): number[][] {
  return column(call(() => engine().f64.rfftfreq(whole("n", n), spacing)));
}

/**
 * Moves the zero frequency to the middle of each chosen axis.
 * @customfunction FFTSHIFT
 * @param x The values as a range of pairs: real part, imaginary part; first axis slowest.
 * @param shape The size of each axis.
 * @param axes The axes to shift, counted from 0.
 * @returns One row for each value: real part, imaginary part.
 */
export function FFTSHIFT(x: Range, shape: Range, axes: Range): number[][] {
  const o = { shape: ints("shape", shape), axes: ints("axes", axes) };
  return pairs(
    call(() => engine().f64.fftshift(flat("x", x), o)),
    2,
  );
}

/**
 * Undoes FFTSHIFT: moves the zero frequency back to the first item of each chosen axis.
 * @customfunction IFFTSHIFT
 * @param x The values as a range of pairs: real part, imaginary part; first axis slowest.
 * @param shape The size of each axis.
 * @param axes The axes to shift, counted from 0.
 * @returns One row for each value: real part, imaginary part.
 */
export function IFFTSHIFT(x: Range, shape: Range, axes: Range): number[][] {
  const o = { shape: ints("shape", shape), axes: ints("axes", axes) };
  return pairs(
    call(() => engine().f64.ifftshift(flat("x", x), o)),
    2,
  );
}

/**
 * Cosine or sine transform of real samples.
 * @customfunction REAL_TRANSFORM
 * @param x The real samples.
 * @param kind 0 to 3 for DCT 1 to 4, 4 to 7 for DST 1 to 4, 8 to 11 for DCT 5 to 8, 12 to 15 for DST 5 to 8.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output.
 */
export function REAL_TRANSFORM(x: Range, kind: number, norm: number): number[][] {
  const o = { kind: pick("kind", REAL_KINDS, kind), norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.realTransform(flat("x", x), o)));
}

/**
 * Inverse of REAL_TRANSFORM of the same kind and norm.
 * @customfunction INVERSE_REAL_TRANSFORM
 * @param x The real values.
 * @param kind 0 to 3 for DCT 1 to 4, 4 to 7 for DST 1 to 4, 8 to 11 for DCT 5 to 8, 12 to 15 for DST 5 to 8.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output.
 */
export function INVERSE_REAL_TRANSFORM(x: Range, kind: number, norm: number): number[][] {
  const o = { kind: pick("kind", REAL_KINDS, kind), norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.inverseRealTransform(flat("x", x), o)));
}

/**
 * Cosine or sine transform with the standard uncertainty of each output.
 * @customfunction REAL_TRANSFORM_U
 * @param x The real samples.
 * @param stdDev One standard uncertainty for all samples, or one for each sample.
 * @param kind 0 to 3 for DCT 1 to 4, 4 to 7 for DST 1 to 4, 8 to 11 for DCT 5 to 8, 12 to 15 for DST 5 to 8.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: value, standard uncertainty.
 */
export function REAL_TRANSFORM_U(x: Range, stdDev: Range, kind: number, norm: number): number[][] {
  const o = {
    kind: pick("kind", REAL_KINDS, kind),
    norm: pick("norm", NORMS, norm),
    stdDev: stdDevOf(stdDev),
  };
  return realRows(call(() => engine().f64.realTransform(flat("x", x), o)));
}

/**
 * A different transform along each axis of an array of complex samples.
 * @customfunction TRANSFORM_AXES
 * @param x The samples as a range of pairs: real part, imaginary part; first axis slowest.
 * @param shape The size of each axis.
 * @param kinds One kind for each axis: 0 none, 1 fft, 2 ifft, 3 to 6 DCT 1 to 4, 7 to 10 DST 1 to 4.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real part, imaginary part.
 */
export function TRANSFORM_AXES(x: Range, shape: Range, kinds: Range, norm: number): number[][] {
  const o = {
    shape: ints("shape", shape),
    kinds: ints("kinds", kinds).map((k) => pick("kinds", AXIS_KINDS, k)),
    norm: pick("norm", NORMS, norm),
  };
  return pairs(
    call(() => engine().f64.transformAxes(flat("x", x), o)),
    2,
  );
}

/**
 * A different transform along each axis, with the exact output variances.
 * @customfunction TRANSFORM_AXES_U
 * @param x The samples as a range of pairs: real part, imaginary part; first axis slowest.
 * @param stdDev One standard uncertainty for all values, or one for each value of x.
 * @param shape The size of each axis.
 * @param kinds One kind for each axis: 0 none, 1 fft, 2 ifft, 3 to 6 DCT 1 to 4, 7 to 10 DST 1 to 4.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function TRANSFORM_AXES_U(
  x: Range,
  stdDev: Range,
  shape: Range,
  kinds: Range,
  norm: number,
): number[][] {
  const o = {
    shape: ints("shape", shape),
    kinds: ints("kinds", kinds).map((k) => pick("kinds", AXIS_KINDS, k)),
    norm: pick("norm", NORMS, norm),
    stdDev: stdDevOf(stdDev),
  };
  const r = call(() => engine().f64.transformAxes(flat("x", x), o));
  return pairs(r.value, 2, r.variance);
}

/**
 * Fourier transforms of several runs of one array of complex samples.
 * @customfunction FFT_BATCH
 * @param x The samples as a range of pairs: real part, imaginary part.
 * @param offsets The start of each run, in samples, and the end of the last run.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real part, imaginary part.
 */
export function FFT_BATCH(x: Range, offsets: Range, direction: number, norm: number): number[][] {
  const o = {
    offsets: ints("offsets", offsets),
    direction: pick("direction", DIRECTIONS, direction),
    norm: pick("norm", NORMS, norm),
  };
  return pairs(
    call(() => engine().f64.fftBatch(flat("x", x), o)),
    2,
  );
}

/**
 * Fourier transforms of several runs, with the exact output variances.
 * @customfunction FFT_BATCH_U
 * @param x The samples as a range of pairs: real part, imaginary part.
 * @param stdDev One standard uncertainty for all values, or one for each value of x.
 * @param offsets The start of each run, in samples, and the end of the last run.
 * @param direction 0 for forward, 1 for inverse.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function FFT_BATCH_U(
  x: Range,
  stdDev: Range,
  offsets: Range,
  direction: number,
  norm: number,
): number[][] {
  const o = {
    offsets: ints("offsets", offsets),
    direction: pick("direction", DIRECTIONS, direction),
    norm: pick("norm", NORMS, norm),
    stdDev: stdDevOf(stdDev),
  };
  const r = call(() => engine().f64.fftBatch(flat("x", x), o));
  return pairs(r.value, 2, r.variance);
}

const WALSH_ORDERS = ["natural", "sequency"] as const;

/**
 * Fourier transform of a real array along chosen axes; the last axis keeps n/2 + 1 values.
 * @customfunction RFFTN
 * @param x The real samples; first axis slowest.
 * @param shape The size of each axis.
 * @param axes The axes to transform, counted from 0.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output of the half spectrum: real part, imaginary part.
 */
export function RFFTN(x: Range, shape: Range, axes: Range, norm: number): number[][] {
  const o = {
    shape: ints("shape", shape),
    axes: ints("axes", axes),
    norm: pick("norm", NORMS, norm),
  };
  return pairs(
    call(() => engine().f64.rfftn(flat("x", x), o)),
    2,
  );
}

/**
 * Fourier transform of a real array along chosen axes, with the exact output variances.
 * @customfunction RFFTN_U
 * @param x The real samples; first axis slowest.
 * @param stdDev One standard uncertainty for all samples, or one for each sample.
 * @param shape The size of each axis.
 * @param axes The axes to transform, counted from 0.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: real, imaginary, variance of real, variance of imaginary,
 *   covariance.
 */
export function RFFTN_U(
  x: Range,
  stdDev: Range,
  shape: Range,
  axes: Range,
  norm: number,
): number[][] {
  const o = {
    shape: ints("shape", shape),
    axes: ints("axes", axes),
    norm: pick("norm", NORMS, norm),
    stdDev: stdDevOf(stdDev),
  };
  const r = call(() => engine().f64.rfftn(flat("x", x), o));
  return pairs(r.value, 2, r.variance);
}

/**
 * Inverse of RFFTN: real samples from the half spectrum. The shape is the shape of the result.
 * @customfunction IRFFTN
 * @param x The half spectrum as a range of pairs: real part, imaginary part.
 * @param shape The size of each axis of the real result.
 * @param axes The axes to transform, counted from 0.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each real sample.
 */
export function IRFFTN(x: Range, shape: Range, axes: Range, norm: number): number[][] {
  const o = {
    shape: ints("shape", shape),
    axes: ints("axes", axes),
    norm: pick("norm", NORMS, norm),
  };
  return column(call(() => engine().f64.irfftn(flat("x", x), o)));
}

/**
 * Inverse of RFFTN with the standard uncertainty of each sample.
 * @customfunction IRFFTN_U
 * @param x The half spectrum as a range of pairs: real part, imaginary part.
 * @param stdDev One standard uncertainty for all values, or one for each value of x.
 * @param shape The size of each axis of the real result.
 * @param axes The axes to transform, counted from 0.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each real sample: value, standard uncertainty.
 */
export function IRFFTN_U(
  x: Range,
  stdDev: Range,
  shape: Range,
  axes: Range,
  norm: number,
): number[][] {
  const o = {
    shape: ints("shape", shape),
    axes: ints("axes", axes),
    norm: pick("norm", NORMS, norm),
    stdDev: stdDevOf(stdDev),
  };
  return realRows(call(() => engine().f64.irfftn(flat("x", x), o)));
}

/**
 * Hartley transform of real samples.
 * @customfunction HARTLEY
 * @param x The real samples.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output.
 */
export function HARTLEY(x: Range, norm: number): number[][] {
  const o = { norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.hartley(flat("x", x), o)));
}

/**
 * Inverse of HARTLEY for the same norm.
 * @customfunction INVERSE_HARTLEY
 * @param x The real values.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output.
 */
export function INVERSE_HARTLEY(x: Range, norm: number): number[][] {
  const o = { norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.inverseHartley(flat("x", x), o)));
}

/**
 * Hartley transform with the standard uncertainty of each output.
 * @customfunction HARTLEY_U
 * @param x The real samples.
 * @param stdDev One standard uncertainty for all samples, or one for each sample.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output: value, standard uncertainty.
 */
export function HARTLEY_U(x: Range, stdDev: Range, norm: number): number[][] {
  const o = { norm: pick("norm", NORMS, norm), stdDev: stdDevOf(stdDev) };
  return realRows(call(() => engine().f64.hartley(flat("x", x), o)));
}

/**
 * Modified cosine transform of a block of 2N samples to N values.
 * @customfunction MDCT
 * @param x The 2N real samples.
 * @param window The 2N window values.
 * @returns One row for each of the N outputs.
 */
export function MDCT(x: Range, window: Range): number[][] {
  const o = { window: flat("window", window) };
  return column(call(() => engine().f64.mdct(flat("x", x), o)));
}

/**
 * Inverse of MDCT: 2N windowed samples from N values.
 * @customfunction IMDCT
 * @param x The N real values.
 * @param window The 2N window values.
 * @returns One row for each of the 2N outputs.
 */
export function IMDCT(x: Range, window: Range): number[][] {
  const o = { window: flat("window", window) };
  return column(call(() => engine().f64.imdct(flat("x", x), o)));
}

/**
 * Walsh-Hadamard transform of real samples; the count is a power of 2.
 * @customfunction WALSH_HADAMARD
 * @param x The real samples.
 * @param order 0 for natural order, 1 for sequency order.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output.
 */
export function WALSH_HADAMARD(x: Range, order: number, norm: number): number[][] {
  const o = { order: pick("order", WALSH_ORDERS, order), norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.walshHadamard(flat("x", x), o)));
}

/**
 * Inverse of WALSH_HADAMARD for the same order and norm.
 * @customfunction INVERSE_WALSH_HADAMARD
 * @param x The real values.
 * @param order 0 for natural order, 1 for sequency order.
 * @param norm 0 for backward, 1 for ortho, 2 for forward scaling.
 * @returns One row for each output.
 */
export function INVERSE_WALSH_HADAMARD(x: Range, order: number, norm: number): number[][] {
  const o = { order: pick("order", WALSH_ORDERS, order), norm: pick("norm", NORMS, norm) };
  return column(call(() => engine().f64.inverseWalshHadamard(flat("x", x), o)));
}
