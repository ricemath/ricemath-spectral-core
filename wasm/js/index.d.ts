/** Real or complex samples. Complex samples are pairs (real, imaginary) in one flat array. */
export type Samples = readonly number[] | Float64Array | Float32Array;
/** A list of sizes. A `bigint` is allowed for a size above 2^53; the largest size is 2^32 - 1. */
export type Sizes = readonly (number | bigint)[] | Uint32Array;
export type Direction = 'forward' | 'inverse';
export type Norm = 'backward' | 'ortho' | 'forward';
export type CoreRealKind = 'dct1' | 'dct2' | 'dct3' | 'dct4' | 'dst1' | 'dst2' | 'dst3' | 'dst4';
export type RealKind = CoreRealKind | 'dct5' | 'dct6' | 'dct7' | 'dct8' | 'dst5' | 'dst6' | 'dst7' | 'dst8';
export type AxisKind = 'none' | 'fft' | 'ifft' | CoreRealKind;
export type WalshOrder = 'natural' | 'sequency';
export type ErrorKind = 'invalid-input' | 'length' | 'overflow' | 'null-pointer' | 'internal';

/** One standard uncertainty for each sample, or one value for all. Complex: (real, imaginary). */
export type StdDev = number | Samples;

/** A complex result with its uncertainty: variance of Re, variance of Im and covariance, per output. */
export interface ComplexWithUncertainty {
  value: Float64Array;
  variance: Float64Array;
}
/** A real result with its standard uncertainty. */
export interface RealWithUncertainty {
  value: Float64Array;
  stdDev: Float64Array;
}

export interface ComplexOptions {
  direction?: Direction;
  norm?: Norm;
}
export interface Polar {
  amplitude: number;
  amplitudeStdDev: number;
  phase: number;
  phaseStdDev: number;
}

/** The error of a call. */
export class SpectralError extends Error {
  constructor(kind: string, argument: string, reason: string);
  readonly kind: ErrorKind | string;
  /** The name of the argument, in camelCase. */
  readonly argument: string;
  readonly reason: string;
}

/** Maps each Rust function to its JavaScript function. */
export const functions: Readonly<Record<string, string>>;

export function init(source?: BufferSource | WebAssembly.Module | Response | URL | string): Promise<void>;

export interface ComplexFunction {
  (x: Samples, options?: ComplexOptions & { stdDev?: undefined }): Float64Array;
  (x: Samples, options: ComplexOptions & { stdDev: StdDev }): ComplexWithUncertainty;
}
export const dftDirect: ComplexFunction;
export const fft: ComplexFunction;

export function rfft(x: Samples, options?: { norm?: Norm; stdDev?: undefined }): Float64Array;
export function rfft(x: Samples, options: { norm?: Norm; stdDev: StdDev }): ComplexWithUncertainty;

export function irfft(x: Samples, options?: { norm?: Norm; n?: number; stdDev?: undefined }): Float64Array;
export function irfft(x: Samples, options: { norm?: Norm; n?: number; stdDev: StdDev }): RealWithUncertainty;

export function realTransform(x: Samples, options: { kind: RealKind; norm?: Norm; stdDev?: undefined }): Float64Array;
export function realTransform(x: Samples, options: { kind: RealKind; norm?: Norm; stdDev: StdDev }): RealWithUncertainty;
export function inverseRealTransform(x: Samples, options: { kind: RealKind; norm?: Norm }): Float64Array;

export function fftn(x: Samples, options: ComplexOptions & { shape: Sizes; axes: Sizes; stdDev?: undefined }): Float64Array;
export function fftn(x: Samples, options: ComplexOptions & { shape: Sizes; axes: Sizes; stdDev: StdDev }): ComplexWithUncertainty;

export function transformAxes(x: Samples, options: { shape: Sizes; kinds: readonly AxisKind[]; norm?: Norm; stdDev?: undefined }): Float64Array;
export function transformAxes(x: Samples, options: { shape: Sizes; kinds: readonly AxisKind[]; norm?: Norm; stdDev: StdDev }): ComplexWithUncertainty;

export function fftBatch(x: Samples, options: ComplexOptions & { offsets: Sizes; stdDev?: undefined }): Float64Array;
export function fftBatch(x: Samples, options: ComplexOptions & { offsets: Sizes; stdDev: StdDev }): ComplexWithUncertainty;

export function fftfreq(n: number | bigint, spacing?: number): Float64Array;
export function rfftfreq(n: number | bigint, spacing?: number): Float64Array;
export function fftshift(x: Samples, options: { shape: Sizes; axes: Sizes }): Float64Array;
export function ifftshift(x: Samples, options: { shape: Sizes; axes: Sizes }): Float64Array;
/** The next product of 2, 3 and 5 that is at least `n`. */
export function nextFastLen(n: number | bigint): number;
/** Amplitude and phase with uncertainties. Throws `SpectralError` when the value is zero within its uncertainty. */
export function polar(value: ArrayLike<number>, variance: ArrayLike<number>): Polar;
/** The size of the module memory in bytes. It does not grow from call to call. */
export function memoryBytes(): number;

export interface RealAxesOptions {
  shape: Sizes;
  axes: Sizes;
  norm?: Norm;
}
export function rfftn(x: Samples, options: RealAxesOptions & { stdDev?: undefined }): Float64Array;
export function rfftn(x: Samples, options: RealAxesOptions & { stdDev: StdDev }): ComplexWithUncertainty;
export function irfftn(x: Samples, options: RealAxesOptions & { stdDev?: undefined }): Float64Array;
export function irfftn(x: Samples, options: RealAxesOptions & { stdDev: StdDev }): RealWithUncertainty;
export function hartley(x: Samples, options?: { norm?: Norm; stdDev?: undefined }): Float64Array;
export function hartley(x: Samples, options: { norm?: Norm; stdDev: StdDev }): RealWithUncertainty;
export function inverseHartley(x: Samples, options?: { norm?: Norm }): Float64Array;
export function mdct(x: Samples, options: { window: Samples }): Float64Array;
export function imdct(x: Samples, options: { window: Samples }): Float64Array;
export function walshHadamard(x: Samples, options?: { order?: WalshOrder; norm?: Norm }): Float64Array;
export function inverseWalshHadamard(x: Samples, options?: { order?: WalshOrder; norm?: Norm }): Float64Array;

export * from './number-forms.js';
