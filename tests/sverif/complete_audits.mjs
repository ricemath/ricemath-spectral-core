import assert from 'node:assert/strict';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { readFileSync } from 'node:fs';
import { permittedNames } from '../../tools/sverif/documents.mjs';
import { rustReplayFaults } from '../../tools/sverif/bindings.mjs';
import { scalarFaults, documentFaults, bindingFaults, reachable } from '../../tools/sverif/audit.mjs';

test('D7.4 resolves named, decimal, divided and epsilon thresholds', () => {
  for (const bound of ['0.000000001', '2.0 * 1e-12', '1e-10 / 2.0', 'LIMIT']) {
    const body = `const LIMIT: f64 = 1e-9; assert!((a-b).abs() <= ${bound});`;
    assert.ok(scalarFaults(body, ['1e-12 absolute']).length, bound);
  }
  assert.ok(scalarFaults('assert!((a-b).abs() <= 32.0 * T::EPSILON);', ['16 epsilon absolute']).length);
});

test('D7.4 rejects an unresolved threshold instead of skipping it', () => {
  assert.ok(scalarFaults('assert!((a-b).abs() <= unknown_bound());', ['1e-12 absolute']).length);
});

test('D6.8 checks wording and unpermitted names as well as paths', () => {
  assert.ok(documentFaults('page.md', 'Utilize the function to facilitate computation.').length);
  assert.ok(documentFaults('page.md', 'Written by Invented Person.').length);
  assert.equal(documentFaults('page.md', 'The function uses caller buffers.').length, 0);
});

test('D7.12 checks each family rather than only rFFT', () => {
  assert.ok(bindingFaults('near(sc.dftDirect(x), want, 16, scale, "dft");').length);
  assert.ok(bindingFaults('near(sc.walshHadamard(x), want, 64, scale, "walsh");').length);
});

test('D7.4 accepts exact, scalar and epsilon coefficients at the ceiling', () => {
  assert.deepEqual(scalarFaults('assert!((a-b).abs() <= 0.0);', ['0: exact']), []);
  assert.deepEqual(scalarFaults('const LIMIT: f64 = 1e-12; assert!((a-b).abs() <= LIMIT);', ['1e-12 absolute']), []);
  assert.deepEqual(scalarFaults('assert!((a-b).abs() <= 16.0 * T::EPSILON);', ['16 epsilon absolute']), []);
});

test('D7.4 never treats an epsilon coefficient as an absolute limit', () => {
  assert.ok(scalarFaults('assert!((a-b).abs() <= 16.0);', ['16 epsilon absolute']).length);
});

test('D7.4 helper arguments are checked at their calls', () => {
  const source = 'fn close(a: f64, b: f64, tol: f64) { assert!((a-b).abs() <= tol); } fn proof() { close(a,b,2.0*1e-12); }';
  assert.ok(scalarFaults(reachable(source, 'proof'), ['1e-12 absolute']).length);
});

test('D7.4 value bounds cannot borrow an energy ceiling', () => {
  assert.ok(scalarFaults('assert!((a-b).abs() <= 1e-10);', ['1e-12 (1 + abs(expected)) for values; 1e-10 input_energy for energy']).length);
});

test('D7.12 checks factor tables used by fresh replays', () => {
  assert.ok(bindingFaults('PY_LIMIT = {"dft_direct": 16.0, "fft": 16.0}').length);
  assert.ok(bindingFaults('const wasmLimit = {dft_direct: 8, rfft: 32};').length);
});

test('D7.12 checks native Go fixture coefficients', () => {
  assert.ok(bindingFaults('replayFloats(t, rep, "rfft", scaleTolerance[T](t, 32), rfftRow)').length);
  assert.equal(bindingFaults('replayFloats(t, rep, "rfft", scaleTolerance[T](t, 16), rfftRow)').length, 0);
});

test('D7.12 checks raw ABI tuple coefficients', () => {
  assert.ok(bindingFaults('const matrix = [["fft", "dft", 32]];').length);
  assert.equal(bindingFaults('const matrix = [["fft", "dft", 16]];').length, 0);
});

test('D7.4 fixture values cannot borrow the variance factor', () => {
  const source = 'for r in common::rows("dft") { close(&got, &r, 16.0); }';
  assert.ok(rustReplayFaults(source, false).faults.length);
  assert.equal(rustReplayFaults(source, true).faults.length, 0);
});

test('D7.12 checks factors assigned within dispatch branches', () => {
  assert.ok(bindingFaults('if family == "dft":\n    actual = m.dft_direct(x)\n    factor = 16\n').length);
  assert.ok(bindingFaults('factor = 64 if "walsh" in family else 64').length);
});

test('D6.8 reads permitted names from bibliography parts', () => {
  const root = fileURLToPath(new URL('../..', import.meta.url));
  const names = permittedNames(root);
  assert.equal(documentFaults('page.md', 'Written by Invented Person.', names).length, 1);
  const holder = readFileSync(new URL('../../LICENSE-MIT', import.meta.url), 'utf8').split('\n')[2].replace(/^Copyright \(c\) \d+ /, '');
  assert.equal(documentFaults('page.md', `Written by ${holder}.`, names).length, 0);
});

test('D6.8 reports long prose without hiding a forbidden name', () => {
  const sentence = Array.from({ length: 40 }, () => 'word').join(' ') + '.';
  assert.ok(documentFaults('page.md', sentence).some((fault) => fault.includes('split this')));
  assert.ok(documentFaults('page.md', sentence + '\nWritten by Invented Person.').some((fault) => fault.includes('unpermitted')));
});

test('D7.4 rejects a reversed error comparison', () => {
  assert.ok(scalarFaults('assert!((a-b).abs() >= 1e-12);', ['1e-12 absolute']).length);
});

test('D7.4 substitutes every helper threshold parameter', () => {
  const source = 'fn compare(a: f64, b: f64, bound: f64) { assert!((a-b).abs() <= bound); } fn proof() { compare(a,b,1e-9); }';
  assert.ok(scalarFaults(reachable(source, 'proof'), ['1e-12 absolute']).some((fault) => fault.includes('exceeds')));
});

test('D7.12 checks Excel variant coefficients and per-component polar limits', () => {
  assert.ok(bindingFaults('dftVariant(fns.FFT, 32, "fft")').length);
  assert.equal(bindingFaults('dftVariant(fns.FFT, 16, "fft")').length, 0);
  assert.ok(bindingFaults('limit: (_row, e) => 1e-14 * (1 + Math.max(...e.map(Math.abs)))').length);
});

test('D7.12 never discards a multiplier in the fixture scale', () => {
  assert.ok(bindingFaults('near(sc.fft(x), want, 16, 100 * row.scale, "fft")').length);
  assert.ok(bindingFaults('near(sc.fft(x), want, unknown(), row.scale, "fft")').length);
});

test('D7.12 compares Ada fixture limits in their named replay procedure', () => {
  assert.ok(bindingFaults('procedure Test_Dft_Replay is begin R.Scale_Limit (16.0, scale); end Test_Dft_Replay;').length);
  assert.equal(bindingFaults('procedure Test_Dft_Replay is begin R.Scale_Limit (8.0, scale); end Test_Dft_Replay;').length, 0);
});

test('D7.12 checks COBOL factors and requires the generated row scale', () => {
  assert.ok(bindingFaults('factor = {"dft_direct": 32}\nlimit = factor * eps * scale').length);
});

test('D6.8 matches a complete attribution rather than allowed name fragments', () => {
  assert.ok(documentFaults('page.md', 'Written by Rice Kevin.', new Set(['Kevin J. Rice'])).length);
  assert.ok(documentFaults('page.rst', 'Maintainer: invented person').length);
});

test('D7.12 rejects a widened scalar polar coefficient', () => {
  assert.ok(bindingFaults('if (Math.abs(got[i] - want[i]) > 1e-10 * (1 + Math.abs(want[i]))) fail("polar")').length);
});

test('D7.12 checks the Ada single-precision polar instantiation', () => {
  assert.ok(bindingFaults('package F32 is new Tests (Float, "f32", 1.0E-4);').length);
});

test('D7.12 checks Python and R component-relative polar helpers', () => {
  assert.ok(bindingFaults('polar\nself.assertLessEqual(abs(g - w), 1e-10 * (1 + abs(w)))').length);
  assert.ok(bindingFaults('polar\nexpect_lte(max(abs(got - r$value) / (1 + abs(r$value))), 1e-10)').length);
});
