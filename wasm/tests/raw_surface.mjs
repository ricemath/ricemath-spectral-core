// Exercise array signatures from the local C header, with both float widths.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const { instance } = await WebAssembly.instantiate(readFileSync(new URL('../../target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm', import.meta.url)), {});
const raw = instance.exports;
const header = readFileSync(new URL('../../capi/include/ricemath_spectral_core.h', import.meta.url), 'utf8');
const nums = (s) => s === '' ? [] : s.split(',').map(Number);
const kinds = ['dct1', 'dct2', 'dct3', 'dct4', 'dst1', 'dst2', 'dst3', 'dst4'];

function invoke(width, name, values, counts, options = {}) {
  const suffix = width === 8 ? '' : '_f32';
  const symbol = `rm_spectralcore_${name}${suffix}`;
  const signature = header.split(`${symbol}(`)[1].split(');')[0].split(', ');
  const owned = [];
  const buffers = {};
  const Float = width === 8 ? Float64Array : Float32Array;
  const alloc = (bytes) => {
    const p = raw.rmw_alloc(Math.max(8, bytes));
    assert.ok(p);
    owned.push([p, Math.max(8, bytes)]);
    return p;
  };
  try {
    const args = signature.map((parameter) => {
      const key = parameter.split(/\s+/).at(-1).replace('*', '');
      if (parameter.includes('*')) {
        if (key === 'detail') {
          buffers.detail = [alloc(104), 104];
          return buffers.detail[0];
        }
        const Type = /size_t|int32_t/.test(parameter) ? Uint32Array : Float;
        const data = values[key] ?? new Array(counts[key] ?? 0).fill(key === 'out' || key === 'variance' || key === 'out_std_dev' ? 37 : 0);
        const p = alloc(data.length * Type.BYTES_PER_ELEMENT);
        new Type(raw.memory.buffer, p, data.length).set(data);
        buffers[key] = [p, data.length];
        return options.nullX && key === 'x' ? 0 : p;
      }
      if (key.endsWith('_len')) {
        const field = key.slice(0, -4);
        if (field === 'out' && options.shortOut) return 0;
        const source = signature.find((p) => p.endsWith(`*${field}`));
        const components = source?.includes('_c') ? 2 : source?.includes('_variance') ? 3 : 1;
        return (values[field]?.length ?? counts[field] ?? 0) / components;
      }
      return values[key] ?? 0;
    });
    const status = raw[symbol](...args);
    const [p, n] = buffers.out;
    const output = Array.from(new Float(raw.memory.buffer, p, n));
    const detail = new Uint8Array(raw.memory.buffer, buffers.detail[0], 104);
    const argument = new TextDecoder().decode(detail.subarray(4, 36)).split('\0')[0];
    const uncertainty = buffers.variance ?? buffers.out_std_dev;
    return { status, argument, output, uncertainty: uncertainty ? Array.from(new Float(raw.memory.buffer, ...uncertainty)) : [] };
  } finally {
    for (const [p, n] of owned.reverse()) raw.rmw_free(p, n);
  }
}

const trig = readFileSync(new URL('../../tests/fixtures/trig.tsv', import.meta.url), 'utf8').trimEnd().split('\n').slice(2).map((s) => s.split('\t'));
for (const width of [8, 4]) {
  const eps = width === 8 ? Number.EPSILON : 2 ** -23;
  for (const family of ['hartley', 'inverse_hartley', 'hartley_u', 'walsh_hadamard', 'inverse_walsh_hadamard', 'mdct', 'imdct']) {
    test(`raw ${family} generated sums f${width * 8}`, () => {
      let checked = 0;
      for (const row of trig.filter((r) => r[0] === family && r[2] === '')) {
        const [norm, order, x, extra, length] = row[1].split(';');
        const n = Number(length);
        const values = { x: nums(x), norm: ['backward', 'ortho', 'forward'].indexOf(norm), order: order === 'natural' ? 0 : 1 };
        if (family === 'hartley_u') values.std_dev = nums(extra);
        else if (family === 'mdct' || family === 'imdct') values.window = nums(extra);
        const got = invoke(width, family, values, { out: n, out_std_dev: n });
        assert.equal(got.status, 0, family);
        const want = nums(row[3]);
        const actual = family === 'hartley_u' ? [...got.output, ...got.uncertainty] : got.output;
        assert.equal(actual.length, want.length);
        const factor = family.includes('walsh') ? 8 : 64;
        actual.forEach((v, i) => assert.ok(Math.abs(v - want[i]) <= factor * eps * Number(row[4]), `${family}: ${v}, ${want[i]}`));
        checked += 1;
      }
      assert.ok(checked >= 10, `${family}: ${checked}`);
    });
  }

  test(`raw shape overflow f${width * 8}`, () => {
    const got = invoke(width, 'fftn', { x: [1, 0], shape: [0xffffffff, 2], ndim: 2, axes: [0, 1] }, { out: 2, scratch: 0 });
    assert.deepEqual([got.status, got.argument], [3, 'shape']);
    assert.ok(got.output.every((v) => v === 37));
  });

  // Each uncertainty export must preserve the plain value bits and give exact zero spread.
  for (const family of ['dft_direct', 'fft', 'rfft', 'irfft', 'real_transform', 'fftn', 'rfftn', 'irfftn', 'transform_axes', 'fft_batch']) {
    test(`raw ${family} uncertainty and errors f${width * 8}`, () => {
      const realInput = ['rfft', 'real_transform', 'rfftn'].includes(family);
      const realOutput = ['irfft', 'real_transform', 'irfftn'].includes(family);
      const values = { x: realInput ? [1, 2, 3, 4] : [1, 0, 2, 0, 3, 0, 4, 0], shape: [2, 2], ndim: 2, axes: [0, 1], kinds: [1, 4], offsets: [0, 1, 4], kind: 1 };
      // A real inverse with n=4 needs three complex bins; N-d shape [2,2] needs four.
      if (family === 'irfft') values.x = [1, 0, 2, 0, 3, 0];
      const out = family === 'rfft' ? 6 : realOutput ? 4 : 8;
      const counts = { out, scratch: 8192, variance: out / 2 * 3, out_std_dev: out };
      const plain = invoke(width, family, values, counts);
      assert.equal(plain.status, 0, family);
      const uncertain = invoke(width, `${family}_u`, { ...values, std_dev: realInput ? [0] : [0, 0] }, counts);
      assert.equal(uncertain.status, 0, `${family}_u`);
      assert.deepEqual(uncertain.output, plain.output);
      assert.ok(uncertain.uncertainty.every((v) => v === 0));
      const badSpread = invoke(width, `${family}_u`, { ...values, std_dev: realInput ? [-1] : [-1, 0] }, counts);
      assert.deepEqual([badSpread.status, badSpread.argument], [1, 'std_dev'], family);
      assert.ok(badSpread.output.every((v) => v === 37));
      assert.ok(badSpread.uncertainty.every((v) => v === 37));
      for (const name of [family, `${family}_u`]) {
        const nonfinite = invoke(width, name, { ...values, x: [NaN, ...values.x.slice(1)], std_dev: realInput ? [0] : [0, 0] }, counts);
        assert.deepEqual([nonfinite.status, nonfinite.argument], [1, 'x'], name);
        assert.ok(nonfinite.output.every((v) => v === 37));
        assert.ok(nonfinite.uncertainty.every((v) => v === 37));
        for (const [options, status, argument] of [[{ nullX: true }, 4, 'x'], [{ shortOut: true }, 2, 'out']]) {
          const got = invoke(width, name, { ...values, std_dev: realInput ? [0] : [0, 0] }, counts, options);
          assert.deepEqual([got.status, got.argument], [status, argument], name);
          assert.ok(got.output.every((v) => v === 37), name);
          assert.ok(got.uncertainty.every((v) => v === 37), name);
        }
      }
    });
  }
}

// Independent coefficients of the defining linear maps. Input dimensions are
// deliberately small, with both endpoints and an interior inverse-real bin.
function coefficient(family, k, j, n) {
  if (family === 'real_transform') return [2 * Math.cos(Math.PI * (j + 0.5) * k / n), 0];
  if (family === 'fft_batch') {
    if ((k === 0) !== (j === 0)) return [0, 0];
    if (k === 0) return [1, 0];
    return coefficient('fft', k - 1, j - 1, 3);
  }
  if (['fftn', 'rfftn', 'irfftn', 'transform_axes'].includes(family)) {
    const [k0, k1, j0, j1] = [Math.floor(k / 2), k % 2, Math.floor(j / 2), j % 2];
    const first = (k0 * j0) % 2 === 0 ? 1 : -1;
    if (family === 'transform_axes') return [first * 2 * Math.cos(Math.PI * (j1 + 0.5) * k1 / 2), 0];
    return [first * ((k1 * j1) % 2 === 0 ? 1 : -1) / (family === 'irfftn' ? 4 : 1), 0];
  }
  const inverse = family === 'irfft';
  const theta = (inverse ? 1 : -1) * 2 * Math.PI * k * j / n;
  const weight = inverse ? (j === 0 || j === n / 2 ? 1 : 2) / n : 1;
  // The imaginary component of a real inverse multiplies -sin(theta).
  return [weight * Math.cos(theta), weight * Math.sin(theta)];
}

for (const width of [8, 4]) {
  const eps = width === 8 ? Number.EPSILON : 2 ** -23;
  for (const family of ['dft_direct', 'fft', 'rfft', 'irfft', 'real_transform', 'fftn', 'rfftn', 'irfftn', 'transform_axes', 'fft_batch']) {
    test(`raw ${family} nonzero defining variance f${width * 8}`, () => {
      const realInput = ['rfft', 'real_transform', 'rfftn'].includes(family);
      const realOutput = ['irfft', 'real_transform', 'irfftn'].includes(family);
      const inputCount = family === 'irfft' ? 3 : 4;
      const outputCount = family === 'rfft' ? 3 : 4;
      // Binary fractions are exactly representable in both widths.
      const spreads = Array.from({ length: inputCount }, (_, j) => [(j + 1) / 8, (j + 1) / 16]);
      const values = {
        x: Array.from({ length: inputCount }, (_, j) => realInput ? [j + 1] : [j + 1, -j / 2]).flat(),
        std_dev: spreads.flatMap((s) => realInput ? [s[0]] : s),
        shape: [2, 2], ndim: 2, axes: [0, 1], kinds: [1, 4], offsets: [0, 1, 4], kind: 1,
      };
      const counts = { out: outputCount * (realOutput ? 1 : 2), scratch: 8192, variance: outputCount * 3, out_std_dev: outputCount };
      const got = invoke(width, `${family}_u`, values, counts);
      assert.equal(got.status, 0, family);
      const expected = [];
      for (let k = 0; k < outputCount; k += 1) {
        let vr = 0; let vi = 0; let cov = 0;
        for (let j = 0; j < inputCount; j += 1) {
          const [a, b] = coefficient(family, k, j, 4);
          const [sr, si] = spreads[j];
          vr += a * a * sr * sr + (realInput ? 0 : b * b * si * si);
          vi += b * b * sr * sr + (realInput ? 0 : a * a * si * si);
          cov += a * b * (sr * sr - (realInput ? 0 : si * si));
        }
        if (realOutput) expected.push(Math.sqrt(vr));
        else expected.push(vr, vi, cov);
      }
      assert.equal(got.uncertainty.length, expected.length);
      const factor = family === 'real_transform' ? 48 : 16;
      const scale = Math.max(1, spreads.reduce((sum, s) => sum + s[0] + s[1], 0) ** 2);
      got.uncertainty.forEach((v, i) => assert.ok(Math.abs(v - expected[i]) <= factor * eps * scale, `${family}: ${v}, ${expected[i]}`));
    });
  }
}
