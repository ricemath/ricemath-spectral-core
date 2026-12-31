// Compile-time checks of the generated overloads, including invalid inputs.
import { rfftF32, fftF32, rfftnRatio, rfftRatio, polarF32 } from '../js/index.js';
import type { ExactInput, Ratio, SingleComplex, Polar } from '../js/index.js';

const pair: Ratio = { num: 1n, den: 3n };
const mixed: ExactInput[] = [1n, pair];
const single: Float32Array = rfftF32([1, 2]);
const measured: SingleComplex = fftF32([1, 0], { stdDev: 0.1 });
const rounded: Float64Array = rfftRatio(mixed);
const axes: Float64Array = rfftnRatio(BigInt64Array.of(1n, 2n), { shape: [2], axes: [0] });
const polar: Polar = polarF32([3, 4], [0, 0, 0]);
void [single, measured, rounded, axes, polar];
// @ts-expect-error Ratio samples have bigint parts.
rfftRatio([{ num: 1, den: 2 }]);
// @ts-expect-error A number is not an exact input.
rfftRatio([1]);
// @ts-expect-error Single precision takes numbers.
rfftF32([1n]);
// @ts-expect-error A ratio form has no uncertainty overload.
rfftRatio([1n], { stdDev: 0.1 });
