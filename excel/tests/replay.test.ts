import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { before, test } from "node:test";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import type { Range } from "../src/functions.ts";
import { bitsOf, list, readFixtures } from "./lib/fixtures.ts";
import type { FixtureRow } from "./lib/fixtures.ts";

// Names that the task lists and the wrapper does not give. The test fails when this list changes.
const UNBOUND = [
  "fft_scratch_len",
  "fftn_scratch_len",
  "real_scratch_len",
  "transform_axes_scratch_len",
  "fft_batch_scratch_len",
];

// Wrapper members with no custom function yet (the Excel functions come in a later row).
// The test fails when a member lacks a function and is not listed, when a listed name gets a
// custom function, and when a listed name leaves the wrapper.
const NO_CUSTOM_FUNCTION_YET = [
  "rfftn",
  "irfftn",
  "hartley",
  "inverse_hartley",
  "mdct",
  "imdct",
  "walsh_hadamard",
  "inverse_walsh_hadamard",
];

const EPS = Number.EPSILON;
const DIRS = ["forward", "inverse"];
const NORMS = ["backward", "ortho", "forward"];
const REAL = ["dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"];
const AXIS = ["none", "fft", "ifft", ...REAL];

/** One way to replay a fixture function: the custom function, the wrapper and the error limit. */
interface Variant {
  /** The custom function, flattened. */
  run(a: readonly string[]): number[];
  /** The wrapper call on the same input, in the same layout. */
  ref(a: readonly string[]): number[];
  /** The part of the result that the fixture holds. */
  view?(raw: number[], a: readonly string[]): number[];
  limit(row: FixtureRow, expected: number[]): number;
}

function column(v: readonly number[]): Range {
  return v.map((x) => [x]);
}

function pairsOf(v: readonly number[]): Range {
  const rows: Range = [];
  for (let i = 0; i + 1 < v.length; i += 2) {
    rows.push([v[i] ?? 0, v[i + 1] ?? 0]);
  }
  return rows;
}

function rowsU(r: { value: Float64Array; variance: Float64Array }): number[] {
  const out: number[] = [];
  for (let k = 0; k < r.value.length / 2; k++) {
    out.push(
      ...Array.from(r.value.subarray(2 * k, 2 * k + 2)),
      ...Array.from(r.variance.subarray(3 * k, 3 * k + 3)),
    );
  }
  return out;
}

function scaled(factor: number): Variant["limit"] {
  return (row) => factor * EPS * Number(row.scale);
}

/** The variances of a `dft_u` row: the fixture rows have no factor, the inverse has 1 / n. */
function varianceView(raw: number[], a: readonly string[]): number[] {
  const n = list(a[1] ?? "").length / 2;
  const f = a[0] === "inverse" ? n * n : 1;
  const out: number[] = [];
  for (let i = 0; i < raw.length; i += 5) {
    out.push(...raw.slice(i + 2, i + 5).map((v) => v * f));
  }
  return out;
}

function dftVariant(
  f: (x: Range, d: number, n: number) => number[][],
  factor: number,
  name: "fft" | "dftDirect",
): Variant {
  const w = wrapper[name];
  return {
    run: (a) =>
      f(pairsOf(list(a[2] ?? "")), DIRS.indexOf(a[0] ?? ""), NORMS.indexOf(a[1] ?? "")).flat(),
    ref: (a) =>
      Array.from(
        w(list(a[2] ?? ""), {
          direction: DIRS[DIRS.indexOf(a[0] ?? "")] as "forward",
          norm: NORMS[NORMS.indexOf(a[1] ?? "")] as "backward",
        }),
      ),
    limit: scaled(factor),
  };
}

function dftUVariant(
  custom: (x: Range, s: Range, d: number, n: number) => number[][],
  factor: number,
  name: "fft" | "dftDirect",
): Variant {
  const ones = (a: readonly string[]): number[] =>
    list(a[1] ?? "").flatMap((_, k) => (k % 2 === 0 ? [1, 0] : []));
  return {
    run: (a) =>
      custom(pairsOf(ones(a)), column(list(a[1] ?? "")), DIRS.indexOf(a[0] ?? ""), 0).flat(),
    ref: (a) =>
      rowsU(
        wrapper[name](ones(a), {
          direction: a[0] === "inverse" ? "inverse" : "forward",
          norm: "backward",
          stdDev: list(a[1] ?? ""),
        }),
      ),
    view: varianceView,
    limit: scaled(factor),
  };
}

const VARIANTS: Record<string, Variant[]> = {
  dft: [dftVariant(fns.DFT_DIRECT, 8, "dftDirect"), dftVariant(fns.FFT, 32, "fft")],
  dft_u: [dftUVariant(fns.DFT_DIRECT_U, 16, "dftDirect"), dftUVariant(fns.FFT_U, 32, "fft")],
  rfft: [
    {
      run: (a) => fns.RFFT(column(list(a[0] ?? "")), 0).flat(),
      ref: (a) => Array.from(wrapper.rfft(list(a[0] ?? ""), { norm: "backward" })),
      limit: scaled(16),
    },
  ],
  fftn: [
    {
      run: (a) =>
        fns
          .FFTN(pairsOf(list(a[2] ?? "")), column(list(a[0] ?? "")), column(list(a[1] ?? "")), 0, 0)
          .flat(),
      ref: (a) =>
        Array.from(
          wrapper.fftn(list(a[2] ?? ""), {
            shape: list(a[0] ?? ""),
            axes: list(a[1] ?? ""),
            direction: "forward",
            norm: "backward",
          }),
        ),
      limit: scaled(16),
    },
  ],
  mixed: [
    {
      run: (a): number[] => {
        const kinds = (a[1] ?? "").split(",").map((k) => AXIS.indexOf(k));
        return fns
          .TRANSFORM_AXES(pairsOf(list(a[2] ?? "")), column(list(a[0] ?? "")), column(kinds), 0)
          .flat();
      },
      ref: (a) =>
        Array.from(
          wrapper.transformAxes(list(a[2] ?? ""), {
            shape: list(a[0] ?? ""),
            kinds: (a[1] ?? "").split(",") as wrapper.AxisKind[],
            norm: "backward",
          }),
        ),
      limit: scaled(16),
    },
  ],
  real_transform: [
    {
      run: (a) => fns.REAL_TRANSFORM(column(list(a[1] ?? "")), REAL.indexOf(a[0] ?? ""), 0).flat(),
      ref: (a) =>
        Array.from(
          wrapper.realTransform(list(a[1] ?? ""), {
            kind: (a[0] ?? "") as wrapper.RealKind,
            norm: "backward",
          }),
        ),
      limit: scaled(48),
    },
  ],
  fftfreq: [freqVariant(fns.FFTFREQ, wrapper.fftfreq)],
  rfftfreq: [freqVariant(fns.RFFTFREQ, wrapper.rfftfreq)],
  polar: [
    {
      run: (a): number[] => {
        const v = a.map(Number);
        return fns.POLAR([[v[0] ?? 0, v[1] ?? 0]], [[v[2] ?? 0, v[3] ?? 0, v[4] ?? 0]])[0] ?? [];
      },
      ref: (a): number[] => {
        const v = a.map(Number);
        const p = wrapper.polar([v[0] ?? 0, v[1] ?? 0], [v[2] ?? 0, v[3] ?? 0, v[4] ?? 0]);
        return [p.amplitude, p.amplitudeStdDev, p.phase, p.phaseStdDev];
      },
      limit: (_row, e) => 1e-14 * (1 + Math.max(...e.map(Math.abs))),
    },
  ],
};

function freqVariant(
  custom: (n: number, s: number) => number[][],
  w: (n: number, s: number) => Float64Array,
): Variant {
  return {
    run: (a) => custom(Number(a[0]), Number(a[1])).flat(),
    ref: (a) => Array.from(w(Number(a[0]), Number(a[1]))),
    limit: (_row, e) => 4 * EPS * e.reduce((m, v) => Math.max(m, Math.abs(v)), 1),
  };
}

before(async (): Promise<void> => {
  const path = process.env.RICEMATH_SPECTRAL_CORE_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_SPECTRAL_CORE_WASM is not set");
  await wrapper.init(readFileSync(path));
  setEngine({ f64: wrapper });
});

const FIXTURES = new URL("../../tests/fixtures/values.tsv", import.meta.url);

await test("every fixture row of a bound function is replayed with equal bits", (): void => {
  const rows = readFixtures(FIXTURES.pathname);
  assert.equal(rows.length, 261, "the number of fixture rows");
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const variants = VARIANTS[row.function];
    if (variants === undefined) {
      unbound.set(row.function, (unbound.get(row.function) ?? 0) + 1);
      continue;
    }
    for (const v of variants) {
      const label = `${row.function} ${row.args.join(";")}`;
      if (row.error !== "") {
        assert.throws(() => v.run(row.args), /#NUM!|#VALUE!/, label);
        continue;
      }
      const raw = v.run(row.args);
      assert.deepEqual(bitsOf(raw), bitsOf(v.ref(row.args)), `bits: ${label}`);
      const got = v.view === undefined ? raw : v.view(raw, row.args);
      const expected = list(row.value);
      assert.equal(got.length, expected.length, `${row.function}: length`);
      const limit = v.limit(row, expected);
      got.forEach((g, k) => {
        const e = expected[k] ?? NaN;
        assert.ok(Math.abs(g - e) <= limit, `${label}: ${String(g)} ${String(e)}`);
      });
    }
    replayed += 1;
  }
  console.log(`replayed ${String(replayed)} rows; not bound: ${JSON.stringify([...unbound])}`);
  assert.ok(replayed > 0, "an empty replay fails");
  // The rows of next_fast_len hold text, not numbers: the next test replays them.
  assert.equal(replayed, 199);
  assert.deepEqual([...unbound], [["next_fast_len", 62]]);
});

await test("next_fast_len rows give equal text", (): void => {
  const rows = readFixtures(FIXTURES.pathname).filter((r) => r.function === "next_fast_len");
  assert.equal(rows.length, 62);
  for (const r of rows) {
    assert.equal(String(fns.NEXT_FAST_LEN(Number(r.args[0]))), r.value);
    assert.equal(wrapper.nextFastLen(Number(r.args[0])), fns.NEXT_FAST_LEN(Number(r.args[0])));
  }
});

await test("every member of the wrapper has a custom function or is listed", (): void => {
  const given = Object.keys(wrapper.functions);
  const table = fns as unknown as Record<string, unknown>;
  const has = (name: string): boolean => typeof table[name.toUpperCase()] === "function";
  const missing = given.filter((name) => !has(name) && !NO_CUSTOM_FUNCTION_YET.includes(name));
  assert.deepEqual(missing, [], `members without a custom function: ${missing.join(", ")}`);
  const stale = NO_CUSTOM_FUNCTION_YET.filter((n) => !given.includes(n) || has(n));
  assert.deepEqual(stale, [], `listed names that are not unbound: ${stale.join(", ")}`);
});

await test("the list of unbound names matches the wrapper", (): void => {
  const given = new Set(Object.keys(wrapper.functions));
  assert.deepEqual(
    UNBOUND.filter((n) => !given.has(n)),
    UNBOUND,
  );
});
