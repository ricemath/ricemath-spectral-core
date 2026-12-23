import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { before, test } from 'node:test';
import * as wrapper from '../../wasm/js/index.js';
import { engine, setEngine } from '../src/engine.ts';
import { DFT_DIRECT, DFT_DIRECT_U, POLAR } from '../src/functions.ts';

// Names that the task lists and the wrapper does not give. The test fails when this list changes.
const UNBOUND = ['fft_scratch_len'];

function bits(values: readonly number[]): bigint[] {
  const view = new DataView(new ArrayBuffer(8));
  return values.map((v) => {
    view.setFloat64(0, v);
    return view.getBigUint64(0);
  });
}

function sameBits(actual: readonly number[], expected: readonly number[]): void {
  assert.deepEqual(bits(actual), bits(expected));
}

const SAMPLES = [
  [1, 0.5],
  [-2, 3],
  [0.25, -1],
  [4, 2],
];

// Module code runs before the hook below, so no engine is set yet.
let earlyError: unknown;
try {
  engine();
} catch (e: unknown) {
  earlyError = e;
}

before(async (): Promise<void> => {
  const path = process.env.RICEMATH_SPECTRAL_CORE_WASM;
  assert.ok(path !== undefined && path !== '', 'RICEMATH_SPECTRAL_CORE_WASM is not set');
  await wrapper.init(readFileSync(path));
  setEngine({ f64: wrapper });
});

await test('engine() before setEngine throws', (): void => {
  assert.ok(earlyError instanceof Error);
  assert.match(earlyError.message, /not loaded/);
  assert.equal(engine().f64, wrapper);
});

await test('the list of unbound names matches the wrapper', (): void => {
  const given = new Set(Object.keys(wrapper.functions));
  const missing = ['fft_scratch_len'].filter((n) => !given.has(n));
  assert.deepEqual(missing, UNBOUND);
});

await test('POLAR equals the wrapper bit for bit', (): void => {
  const p = wrapper.polar([3, 4], [0.01, 0.02, 0.003]);
  const row = POLAR([[3, 4]], [[0.01, 0.02, 0.003]])[0] ?? [];
  sameBits(row, [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev]);
});

await test('DFT_DIRECT equals the wrapper bit for bit', (): void => {
  for (const [dirNum, dir] of [
    [0, 'forward'],
    [1, 'inverse'],
  ] as const) {
    for (const [normNum, norm] of [
      [0, 'backward'],
      [1, 'ortho'],
      [2, 'forward'],
    ] as const) {
      const expected = wrapper.dftDirect(SAMPLES.flat(), { direction: dir, norm });
      sameBits(DFT_DIRECT(SAMPLES, dirNum, normNum).flat(), Array.from(expected));
    }
  }
});

await test('DFT_DIRECT_U equals the wrapper bit for bit', (): void => {
  const r = wrapper.dftDirect(SAMPLES.flat(), { direction: 'forward', norm: 'ortho', stdDev: 0.1 });
  const rows = DFT_DIRECT_U(SAMPLES, [[0.1]], 0, 1);
  assert.equal(rows.length, SAMPLES.length);
  rows.forEach((row, k) => {
    sameBits(row, [
      ...Array.from(r.value.subarray(2 * k, 2 * k + 2)),
      ...Array.from(r.variance.subarray(3 * k, 3 * k + 3)),
    ]);
  });
});

await test('an invalid input throws #NUM! naming the input', (): void => {
  assert.throws(() => DFT_DIRECT(SAMPLES, 7, 0), /#NUM!.*direction/);
  assert.throws(() => DFT_DIRECT(SAMPLES, 0, 1.5), /#NUM!.*norm/);
  assert.throws(() => POLAR([[0, 0]], [[0, 0, 0]]), /#NUM!/);
  assert.throws(() => POLAR([[1, 2, 3]], [[0, 0, 0]]), /#NUM!.*value/);
});
