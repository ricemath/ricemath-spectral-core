import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";

// Given the new custom functions, when they run, then the values follow the definitions and equal
// the wrapper, and invalid input gives a #NUM! error. The values follow from the definitions.
const SAMPLES = [[1], [2], [3], [4]];

function near(actual: number[][], expected: number[]): void {
  assert.equal(actual.length, expected.length);
  expected.forEach((v, i) => {
    assert.ok(Math.abs((actual[i]?.[0] ?? Number.NaN) - v) < 1e-9, `row ${String(i)}`);
  });
}

before(async (): Promise<void> => {
  const path = process.env.RICEMATH_SPECTRAL_CORE_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_SPECTRAL_CORE_WASM is not set");
  await wrapper.init(readFileSync(path));
  setEngine({ f64: wrapper });
});

await test("HARTLEY, WALSH_HADAMARD and their inverses", (): void => {
  near(fns.HARTLEY([[1], [0], [0], [0]], 0), [1, 1, 1, 1]);
  near(fns.INVERSE_HARTLEY(fns.HARTLEY(SAMPLES, 0), 0), [1, 2, 3, 4]);
  near(fns.WALSH_HADAMARD([[1], [1], [1], [1]], 0, 0), [4, 0, 0, 0]);
  near(fns.INVERSE_WALSH_HADAMARD(fns.WALSH_HADAMARD(SAMPLES, 1, 1), 1, 1), [1, 2, 3, 4]);
  const u = fns.HARTLEY_U([[1], [0], [0], [0]], [[1]], 0);
  assert.deepEqual(
    u.map((r) => r[1]),
    [2, 2, 2, 2],
  );
});

await test("MDCT and IMDCT give N and 2N values", (): void => {
  const w = [[1], [1], [1], [1]];
  const m = fns.MDCT(SAMPLES, w);
  assert.equal(m.length, 2);
  assert.equal(fns.IMDCT(m, w).length, 4);
});

await test("RFFTN, IRFFTN and the _u forms", (): void => {
  const half = fns.RFFTN(SAMPLES, [[2], [2]], [[0], [1]], 0);
  assert.deepEqual(
    half.map((r) => r[0]),
    [10, -2, -4, 0],
  );
  near(fns.IRFFTN(half, [[2], [2]], [[0], [1]], 0), [1, 2, 3, 4]);
  const u = fns.RFFTN_U(SAMPLES, [[1]], [[2], [2]], [[0], [1]], 0);
  assert.equal(u.length, 4);
  assert.equal(u[0]?.length, 5);
  const r = fns.IRFFTN_U(half, [[1]], [[2], [2]], [[0], [1]], 0);
  assert.equal(r.length, 4);
  assert.equal(r[0]?.length, 2);
});

await test("DCT and DST types 5 to 8 are reachable through kind 8 to 15", (): void => {
  for (let kind = 8; kind < 16; kind++) {
    near(fns.INVERSE_REAL_TRANSFORM(fns.REAL_TRANSFORM(SAMPLES, kind, 0), kind, 0), [1, 2, 3, 4]);
  }
  assert.throws(() => fns.REAL_TRANSFORM(SAMPLES, 16, 0), /#NUM!/);
});

await test("invalid input gives #NUM!", (): void => {
  assert.throws(() => fns.HARTLEY([], 0), /#VALUE!/);
  assert.throws(() => fns.WALSH_HADAMARD([[1], [2], [3]], 0, 0), /#NUM!/);
  assert.throws(() => fns.WALSH_HADAMARD(SAMPLES, 2, 0), /#NUM!/);
  assert.throws(() => fns.MDCT([[1], [2], [3]], [[1], [1], [1]]), /#NUM!/);
  assert.throws(() => fns.RFFTN(SAMPLES, [[2], [2]], [[5]], 0), /#NUM!/);
});
