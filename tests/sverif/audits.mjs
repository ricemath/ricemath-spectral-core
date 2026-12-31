import assert from 'node:assert/strict';
import test from 'node:test';
import { bindingFaults, documentFaults, reachable, scalarFaults, specEntries } from '../../tools/sverif/audit.mjs';

test('a widened second component fails even when the first anchor remains', () => {
  const body = 'assert!((u.re-v.re).abs() < 1e-12); assert!((u.im-v.im).abs() < 1e-11);';
  assert.equal(scalarFaults(body, ['1e-12 absolute per component']).length, 1);
});

test('a multiplied threshold fails', () => {
  assert.ok(scalarFaults('assert!((a-b).abs() < 100.0 * 1e-12);', ['1e-12 absolute']).length);
});

test('local helper bodies are visited', () => {
  const source = 'fn replay<T>() { assert!((a-b).abs()<1e-10); } fn proof() { replay::<f64>(); }';
  assert.ok(scalarFaults(reachable(source, 'proof'), ['1e-12 absolute']).length);
});

test('unknown validation tests and missing numeric fields fail', () => {
  assert.throws(() => reachable('fn unrelated() {}', 'proof'), /missing test/);
  assert.throws(() => specEntries('validation:\n  - route: "P"\n    test: "a::b"'), /missing validation/);
});

test('machine paths and development branches fail outside code', () => {
  assert.equal(documentFaults('page.md', `Install from ${String.fromCharCode(47)}${['home', 'example', 'package'].join('/')}.`).length, 1);
  assert.equal(documentFaults('page.md', `Build ${['dev', 1234].join('-')} before use.`).length, 1);
  assert.equal(documentFaults('page.md', 'Read tests/data/plain_api.tsv.').length, 0);
  assert.equal(documentFaults('page.md', 'The transform uses caller buffers.').length, 0);
});


test('binding rFFT factor cannot exceed the Rust fixture factor', () => {
  assert.ok(bindingFaults('run("rfft", rfftRow(t, p), rfftRow(t, c), scaled[T](32))').length);
  assert.equal(bindingFaults('run("rfft", rfftRow(t, p), rfftRow(t, c), scaled[T](16))').length, 0);
});

test('polar bounds must be per component', () => {
  assert.ok(bindingFaults('1e-14 * (1 + max(map(abs, real(expected))))').length);
});
