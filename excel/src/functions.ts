import { call, engine, invalidInput } from './engine.ts';

/** A range of cells, row by row. */
export type Range = number[][];

const DIRECTIONS = ['forward', 'inverse'] as const;
const NORMS = ['backward', 'ortho', 'forward'] as const;

function flat(name: string, r: Range): number[] {
  const out: number[] = [];
  for (const row of r) {
    for (const v of row) {
      if (typeof v !== 'number' || !Number.isFinite(v)) {
        invalidInput(name, 'must hold finite numbers');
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
  const r = call(() => engine().f64.polar(flat('value', value), flat('variance', variance)));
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
  const d = pick('direction', DIRECTIONS, direction);
  const n = pick('norm', NORMS, norm);
  const out = call(() => engine().f64.dftDirect(flat('x', x), { direction: d, norm: n }));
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
  const d = pick('direction', DIRECTIONS, direction);
  const n = pick('norm', NORMS, norm);
  const sd = flat('stdDev', stdDev);
  const r = call(() =>
    engine().f64.dftDirect(flat('x', x), {
      direction: d,
      norm: n,
      stdDev: sd.length === 1 ? (sd[0] ?? 0) : sd,
    }),
  );
  return pairs(r.value, 2, r.variance);
}
