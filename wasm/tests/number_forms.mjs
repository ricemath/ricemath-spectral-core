// Number forms: shared-table coverage, example parity and conversion boundaries.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as sc from '../js/index.js';

const rows = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trimEnd().split('\n').slice(1).map((line) => line.split('\t'));

test('each listed form has a typed JavaScript export', () => {
  const types = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  for (const [, name, , f32, , ratio, integer] of rows) {
    for (const [form, suffix] of [[f32, 'F32'], [ratio, 'Ratio'], [integer, 'Ratio']]) {
      const js = `${sc.functions[name]}${suffix}`;
      if (form === '-') {
        if (sc.functions[name]) assert.equal(sc[js], undefined, js);
      } else {
        assert.equal(typeof sc[js], 'function', js);
        assert.match(types, new RegExp(`export (function|const) ${js}\\b`));
      }
    }
  }
});

await sc.init(readFileSync(new URL('../../target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm', import.meta.url)));
const { cases } = await import('./number-examples.js');

// The shared examples use flat Rust slices and enum choices. Output and scratch slices are omitted.
function exampleArgs(name, example) {
  const slices = [...example.matchAll(/(?<!mut )&\[([^\]]*)\]/g)].map((m) => {
    const [body, count] = m[1].split(';');
    return count === undefined ? body.split(',').map(Number) : new Array(Number(count)).fill(Number(body));
  });
  if (name === 'fftfreqF32') {
    const size = Number(example.match(/; (\d+)\]/)[1]);
    return [size, Number(example.split(',')[0])];
  }
  if (name === 'rfftfreqF32') return example.split(',').slice(0, 2).map(Number);
  if (name === 'polarF32') return [[3, 4], [0.01, 0.02, 0.005]];
  const x = slices[0] ?? [1, 0, 2, 0];
  const options = {};
  if (/RealTransform/.test(name) || name === 'realTransformF32') {
    options.kind = example.match(/RealKind::(\w+)/)[1].toLowerCase();
  }
  if (/mdct/i.test(name)) options.window = slices[1];
  if (['rfftnF32', 'rfftnRatio'].includes(name)) {
    options.shape = slices[1]; options.axes = slices[2];
  } else if (['fftnF32', 'irfftnF32', 'transformAxesF32'].includes(name)) {
    options.shape = [2]; options.axes = [0];
    if (name === 'transformAxesF32') options.kinds = ['fft'];
  }
  if (name === 'fftBatchF32') options.offsets = [0, x.length / 2];
  return [x, options];
}

// Round real arguments and results independently of the binding helper.
function round(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Float32Array.from(value, Math.fround);
  return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, round(v)]));
}

for (const row of cases) {
  test(`${row.name}F32 shared example agrees with rounded plain call`, () => {
    const args = exampleArgs(`${row.name}F32`, row.example);
    const rounded = args.map((a, i) => {
      if (i === 1 && typeof a === 'object' && !Array.isArray(a)) {
        return { ...a, ...(a.window ? { window: Array.from(a.window, Math.fround) } : {}) };
      }
      // Frequency counts remain integers.
      return typeof a === 'number' ? (i === 0 ? a : Math.fround(a)) : Array.from(a, Math.fround);
    });
    assert.deepEqual(sc[`${row.name}F32`](...args), round(sc[row.name](...rounded)));
    assert.deepEqual(args, exampleArgs(`${row.name}F32`, row.example), 'caller input changed');
  });
}

for (const name of ['rfft', 'rfftn']) {
  const row = cases.find((r) => r.name === name);
  const [x, options] = exampleArgs(`${name}Ratio`, row.example);
  test(`${name}Ratio integer, ratio and mixed examples keep the plain bits`, () => {
    for (const values of [x.map(BigInt), x.map((v) => ({ num: BigInt(v), den: 1n })),
      x.map((v, i) => i % 2 ? BigInt(v) : { num: BigInt(v), den: 1n }), BigInt64Array.from(x, BigInt)]) {
      assert.deepEqual(sc[`${name}Ratio`](values, options), sc[name](x, options));
    }
    const fractions = x.map((v) => ({ num: BigInt(v), den: -3n }));
    assert.deepEqual(sc[`${name}Ratio`](fractions, options), sc[name](x.map((v) => v / -3), options));
  });
  test(`${name}Ratio refuses lossy integers, invalid types, zero denominators and out of range parts`, () => {
    const invalid = [2n ** 53n + 1n, -(2n ** 53n + 1n), 2n ** 63n, -(2n ** 63n) - 1n,
      { num: 1n, den: 0n }, { num: 2n ** 63n, den: 1n }, { num: 1n, den: 2n ** 63n },
      1, { num: 1, den: 2n }, null];
    for (const value of invalid) {
      assert.throws(() => sc[`${name}Ratio`]([value, ...x.slice(1).map(BigInt)], options),
        (e) => e instanceof sc.SpectralError && e.argument === 'x');
    }
    for (const value of [2n ** 53n, 2n ** 53n + 2n, -(2n ** 63n)]) {
      assert.deepEqual(sc[`${name}Ratio`]([value, ...x.slice(1).map(BigInt)], options),
        sc[name]([Number(value), ...x.slice(1)], options));
    }
  });
}

test('f32 rounds inputs, output, optional uncertainty and window without rounding dimensions', () => {
  const input = [0.1, 0.2, 0.3, 0.4];
  assert.deepEqual(sc.rfftF32(input), round(sc.rfft(input.map(Math.fround))));
  assert.deepEqual(sc.rfftF32(input, { stdDev: 0.1 }),
    round(sc.rfft(input.map(Math.fround), { stdDev: Math.fround(0.1) })));
  assert.deepEqual(sc.hartleyF32(input, { stdDev: [0.1] }),
    round(sc.hartley(input.map(Math.fround), { stdDev: [Math.fround(0.1)] })));
  assert.deepEqual(sc.mdctF32(input, { window: input }),
    round(sc.mdct(input.map(Math.fround), { window: input.map(Math.fround) })));
  assert.throws(() => sc.rfftF32([1e39]), sc.SpectralError);
  assert.throws(() => sc.rfftF32([3e38, 3e38]), sc.SpectralError);
  assert.throws(() => sc.fftfreqF32(3, 1e39), sc.SpectralError);
  assert.throws(() => sc.rfftF32([1], { stdDev: 1e39 }), sc.SpectralError);
  assert.throws(() => sc.mdctF32([1, 2], { window: [1e39, 1] }), sc.SpectralError);
  assert.throws(() => sc.rfftF32([1n]), sc.SpectralError);
  assert.throws(() => sc.rfftF32([NaN]), sc.SpectralError);
});


test('ratio conversion rounds once with ties to even and both signs', () => {
  const half = 2n ** 53n;
  const triples = [
    [half + 1n, 3n, Number((half + 1n) / 3n)],
    [half + 1n, 1n, Number(half)],
    [half + 3n, 1n, Number(half + 4n)],
    [half + 1n, 2n, Number(half / 2n)],
    [1n, -(2n ** 63n), -(2 ** -63)],
    [-(2n ** 63n), -(2n ** 63n), 1],
  ];
  for (const [num, den, expected] of triples) {
    assert.deepEqual(sc.rfftRatio([{ num, den }]), sc.rfft([expected]));
    if (num !== -(2n ** 63n)) {
      assert.deepEqual(sc.rfftRatio([{ num: -num, den }]), sc.rfft([-expected]));
    }
  }
  assert.throws(() => sc.rfftRatio([1n], { stdDev: [1n] }),
    (e) => e instanceof sc.SpectralError && e.argument === 'stdDev');
});
