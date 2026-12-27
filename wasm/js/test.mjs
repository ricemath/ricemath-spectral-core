// Replays the fixtures under Node and checks the package. Run: node wasm/js/test.mjs <wasm file>
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import * as sc from './index.js';

const wasmFile = process.argv[2] ?? new URL('./spectral_core.wasm', import.meta.url);
const bytes = readFileSync(wasmFile);
await sc.init(bytes);

const table = readFileSync(new URL('../../tests/fixtures/values.tsv', import.meta.url), 'utf8')
  .split('\n').slice(2).filter((l) => l !== '').map((l) => l.split('\t'))
  .map(([fn, args, error, value, scale]) => ({ fn, args: args.split(';'), error, value, scale }));
const rows = (fn) => table.filter((r) => r.fn === fn);
const nums = (s) => (s === '' ? [] : s.split(',').map(Number));
const near = (got, want, eps, scale, label) => {
  assert.equal(got.length, want.length, label);
  const limit = eps * Number.EPSILON * Number(scale);
  got.forEach((g, i) => assert.ok(Math.abs(g - want[i]) <= limit, `${label}: ${g} != ${want[i]}`));
};
const DETAIL = 104;
let checked = 0;
const done = () => { checked += 1; };

// 1. Coverage: each Rust export has a JavaScript function and a type.
const module = new WebAssembly.Module(bytes);
const rust = new Set(WebAssembly.Module.exports(module).map((e) => e.name)
  .filter((n) => n.startsWith('rm_spectralcore_') && !n.endsWith('_f32') && !n.endsWith('_scratch_len'))
  .map((n) => n.slice('rm_spectralcore_'.length).replace(/_u$/, '')));
const dts = readFileSync(new URL('./index.d.ts', import.meta.url), 'utf8');
for (const name of rust) {
  const js = sc.functions[name];
  assert.ok(js, `no JavaScript name for ${name}`);
  assert.equal(typeof sc[js], 'function', js);
  assert.match(dts, new RegExp(`export (function|const) ${js}\\b`), `no type for ${js}`);
  done();
}
for (const js of Object.values(sc.functions)) assert.equal(typeof sc[js], 'function');

// 2. Fixtures.
const bigNorm = ['backward', 'ortho', 'forward'];
for (const r of rows('dft')) {
  const x = nums(r.args[2]);
  near(sc.dftDirect(x, { direction: r.args[0], norm: r.args[1] }), nums(r.value), 8, r.scale, 'dft');
  near(sc.fft(x, { direction: r.args[0], norm: r.args[1] }), nums(r.value), 16, r.scale, 'fft');
  done();
}
for (const r of rows('dft_u')) {
  const sd = nums(r.args[1]);
  const x = sd.map((_, i) => (i % 2 === 0 ? 1 : 0));
  const u = sc.fft(x, { direction: r.args[0], stdDev: sd });
  const want = nums(r.value);
  const n = sd.length / 2;
  const got = r.args[0] === 'inverse' ? Array.from(u.variance, (v) => v * n * n) : u.variance;
  near(got, want, 16, r.scale, 'fft_u');
  assert.deepEqual(u.value, sc.fft(x, { direction: r.args[0] }));
  const d = sc.dftDirect(x, { direction: r.args[0], stdDev: sd });
  near(r.args[0] === 'inverse' ? Array.from(d.variance, (v) => v * n * n) : d.variance, got, 64, r.scale, 'dft_u');
  done();
}
for (const r of rows('rfft')) {
  near(sc.rfft(nums(r.args[0])), nums(r.value), 16, r.scale, 'rfft');
  done();
}
for (const r of rows('real_transform')) {
  near(sc.realTransform(nums(r.args[1]), { kind: r.args[0] }), nums(r.value), 48, r.scale, 'real_transform');
  done();
}
for (const r of rows('fftn')) {
  const out = sc.fftn(nums(r.args[2]), { shape: nums(r.args[0]), axes: nums(r.args[1]) });
  near(out, nums(r.value), 16, r.scale, 'fftn');
  done();
}
for (const r of rows('mixed')) {
  const out = sc.transformAxes(nums(r.args[2]), { shape: nums(r.args[0]), kinds: r.args[1].split(',') });
  near(out, nums(r.value), 16, r.scale, 'mixed');
  done();
}
for (const r of rows('fftfreq')) {
  assert.deepEqual(Array.from(sc.fftfreq(Number(r.args[0]), Number(r.args[1]))), nums(r.value));
  done();
}
for (const r of rows('rfftfreq')) {
  assert.deepEqual(Array.from(sc.rfftfreq(Number(r.args[0]), Number(r.args[1]))), nums(r.value));
  done();
}
for (const r of rows('next_fast_len')) {
  assert.equal(sc.nextFastLen(Number(r.args[0])), Number(r.value));
  done();
}
for (const r of rows('polar')) {
  const v = r.args.map(Number);
  const p = sc.polar(v.slice(0, 2), v.slice(2));
  const got = [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev];
  nums(r.value).forEach((e, i) => assert.ok(Math.abs(got[i] - e) <= 1e-14 * (1 + Math.abs(e))));
  done();
}

// 3. Errors name the argument and the reason, and give the memory back.
const bad = (f, argument, kind) => {
  try { f(); } catch (e) {
    assert.ok(e instanceof sc.SpectralError, String(e));
    assert.equal(e.argument, argument);
    assert.ok(e.reason.length > 0);
    if (kind) assert.equal(e.kind, kind);
    return;
  }
  assert.fail(`no error for ${argument}`);
};
bad(() => sc.fft([1, 2], { stdDev: [-1] }), 'stdDev', 'invalid-input');
bad(() => sc.fft([1, 2], { stdDev: NaN }), 'stdDev', 'invalid-input');
bad(() => sc.fft([1, 2, 3, 4], { stdDev: [1, 1, 1, 1, 1, 1] }), 'stdDev');
bad(() => sc.fft([1, 2], { norm: 'x' }), 'norm');
bad(() => sc.fft([1, 2, 3]), 'x');
bad(() => sc.fft([Infinity, 0]), 'x');
bad(() => sc.realTransform([1, 2], { kind: 'dct9' }), 'kind');
bad(() => sc.fftn([1, 0, 2, 0], { shape: [3], axes: [0] }), 'x');
bad(() => sc.polar([0, 0], [1, 1, 0]), 'value');
done();
const before = sc.memoryBytes();
for (let i = 0; i < 3000; i += 1) {
  sc.fft([1, 2, 3, 4], { stdDev: 0.5 });
  bad(() => sc.fft([1, 2, 3, 4], { stdDev: [-1] }), 'stdDev');
  bad(() => sc.fftn([1, 0, 2, 0], { shape: [3], axes: [0] }), 'x');
}
assert.equal(sc.memoryBytes(), before);
done();

// 4. Uncertainty: same bits as the plain call, zeros give zero, an exact value for a sum.
const x = [0.5, -1.25, 2, 0.75, -3, 1, 0.125, 4, 2.5, -0.5];
for (const norm of bigNorm) {
  const plain = sc.fft(x, { norm });
  const withU = sc.fft(x, { norm, stdDev: new Array(10).fill(0) });
  assert.deepEqual(withU.value, plain);
  assert.ok(withU.variance.every((v) => v === 0));
  const r = sc.rfft([1, 2, 3, 4, 5], { norm, stdDev: 0 });
  assert.deepEqual(r.value, sc.rfft([1, 2, 3, 4, 5], { norm }));
  const c = sc.realTransform([1, 2, 3, 4, 5], { kind: 'dct2', norm, stdDev: [0] });
  assert.deepEqual(c.value, sc.realTransform([1, 2, 3, 4, 5], { kind: 'dct2', norm }));
  assert.ok(c.stdDev.every((v) => v === 0));
  const back = sc.irfft(r.value, { norm, n: 5, stdDev: new Array(r.value.length).fill(0) });
  assert.deepEqual(back.value, sc.irfft(r.value, { norm, n: 5 }));
}
// y_0 of a length-4 sum has variance sum of std_dev^2: 4 * 0.25.
const sum = sc.fft([1, 0, 1, 0, 1, 0, 1, 0], { stdDev: 0.5 });
near(sum.variance.slice(0, 3), [1, 1, 0], 4, 1, 'variance of the sum');
// A batch has the bits of fft on each row.
const batch = sc.fftBatch([1, 2, 3, 4, 5, 6], { offsets: [0, 1, 3] });
assert.deepEqual(batch.slice(0, 2), sc.fft([1, 2]));
assert.deepEqual(batch.slice(2), sc.fft([3, 4, 5, 6]));
assert.deepEqual(sc.ifftshift(sc.fftshift([0, 0, 1, 0, 2, 0, 3, 0], { shape: [4], axes: [0] }), { shape: [4], axes: [0] }),
  Float64Array.from([0, 0, 1, 0, 2, 0, 3, 0]));
done();

// New transforms: they agree with the Rust results (values from the definitions) and round-trip.
const close = (got, want, label) => near(Array.from(got), want, 64, 1, label);
close(sc.rfftn([1, 2, 3, 4], { shape: [2, 2], axes: [0, 1] }), [10, 0, -2, 0, -4, 0, 0, 0], 'rfftn');
close(sc.irfftn([10, 0, -2, 0, -4, 0, 0, 0], { shape: [2, 2], axes: [0, 1] }), [1, 2, 3, 4], 'irfftn');
close(sc.hartley([1, 2, 3, 4]), [10, -4, -2, 0], 'hartley');
close(sc.inverseHartley(sc.hartley([1, 2, 3, 4])), [1, 2, 3, 4], 'inverse hartley');
close(sc.walshHadamard([1, 2, 3, 4]), [10, -2, -4, 0], 'walsh');
close(sc.inverseWalshHadamard(sc.walshHadamard([1, 2, 3, 4], { order: 'sequency' }), { order: 'sequency' }), [1, 2, 3, 4], 'walsh back');
// The two expected values have 6 digits, so the bound is 1e-5.
near(Array.from(sc.mdct([1, 2, 3, 4], { window: [1, 1, 1, 1] })), [-6.84984, -1.754904], 64, 1e9, 'mdct');
assert.equal(sc.imdct([1, 2], { window: [1, 1, 1, 1] }).length, 4);
for (const kind of ['dct5', 'dct6', 'dct7', 'dct8', 'dst5', 'dst6', 'dst7', 'dst8']) {
  assert.equal(sc.realTransform([1, 2, 3, 4, 5], { kind }).length, 5, kind);
}
const hu = sc.hartley([1, 2, 3, 4], { stdDev: 0.5 });
assert.deepEqual(hu.value, sc.hartley([1, 2, 3, 4]));
bad(() => sc.walshHadamard([1, 2, 3]), 'x');
bad(() => sc.walshHadamard([1, 2], { order: 'x' }), 'order');
bad(() => sc.mdct([1, 2, 3], { window: [1, 1, 1] }), 'x');
bad(() => sc.rfftn([1, 2, 3], { shape: [2, 2], axes: [0, 1] }), 'x');
done();

// float_routes_and_errors: the f32 and f64 C entry points of the module, called directly. Values
// stay within 8 eps of the oracle (the bound of the C replay) and the f32 route has the f32 bits;
// bad inputs give the same class and argument on both routes as on the C side.
const raw = (await WebAssembly.instantiate(module, {})).exports;
const rawDft = (suffix, x, direction, norm, { nullX = false, outLen } = {}) => {
  const size = suffix === '' ? 8 : 4; // bytes per float
  const n = x.length / 2;
  const xs = raw.rmw_alloc(x.length * size);
  const out = raw.rmw_alloc(x.length * size);
  const detail = raw.rmw_alloc(DETAIL);
  try {
    const view = suffix === '' ? new Float64Array(raw.memory.buffer, xs, x.length)
      : new Float32Array(raw.memory.buffer, xs, x.length);
    view.set(x);
    const fn = raw[`rm_spectralcore_dft_direct${suffix}`];
    const status = fn(nullX ? 0 : xs, n, direction, norm, out, outLen ?? n, detail);
    const buf = raw.memory.buffer;
    const result = suffix === '' ? Array.from(new Float64Array(buf, out, x.length))
      : Array.from(new Float32Array(buf, out, x.length));
    const bytes = new Uint8Array(buf, detail, DETAIL);
    const text = (from, len) => {
      const part = bytes.subarray(from, from + len);
      const end = part.indexOf(0);
      return new TextDecoder().decode(end < 0 ? part : part.subarray(0, end));
    };
    return { status, result, kind: new Int32Array(buf, detail, 1)[0], argument: text(4, 32) };
  } finally {
    raw.rmw_free(xs, x.length * size);
    raw.rmw_free(out, x.length * size);
    raw.rmw_free(detail, DETAIL);
  }
};
for (const r of rows('dft').filter((_, i) => i % 3 === 0).slice(0, 20)) {
  const x = nums(r.args[2]);
  const direction = r.args[0] === 'forward' ? 0 : 1;
  const norm = bigNorm.indexOf(r.args[1]);
  const want = nums(r.value);
  const f64 = rawDft('', x, direction, norm);
  assert.equal(f64.status, 0);
  near(f64.result, want, 8, r.scale, 'raw f64');
  assert.deepEqual(f64.result, Array.from(sc.dftDirect(x, { direction: r.args[0], norm: r.args[1] })));
  const f32 = rawDft('_f32', x, direction, norm);
  assert.equal(f32.status, 0);
  near(f32.result, want, 8 * 2 ** 29, r.scale, 'raw f32'); // f32 epsilon is 2^29 times larger
  done();
}
for (const suffix of ['', '_f32']) {
  const x = [1, 0, 2, 0];
  const badDirection = rawDft(suffix, x, 7, 0);
  assert.deepEqual([badDirection.status, badDirection.kind, badDirection.argument], [1, 1, 'direction']);
  const badNorm = rawDft(suffix, x, 0, 9);
  assert.deepEqual([badNorm.status, badNorm.kind, badNorm.argument], [1, 1, 'norm']);
  const nullX = rawDft(suffix, x, 0, 0, { nullX: true });
  assert.deepEqual([nullX.status, nullX.kind, nullX.argument], [4, 4, 'x']);
  const shortOut = rawDft(suffix, x, 0, 0, { outLen: 1 });
  assert.equal(shortOut.status, 2);
  assert.equal(shortOut.argument, 'out');
  done();
}

console.log(`node replay ok: ${checked} groups`);
