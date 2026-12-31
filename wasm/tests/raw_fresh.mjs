// Replay independent fresh points at the raw ABI for both float widths.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const bytes = readFileSync(new URL("../../target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm", import.meta.url));
const { instance } = await WebAssembly.instantiate(bytes, {});
const raw = instance.exports;
const rows = readFileSync(new URL("../../tests/sverif/generated/fresh_points.tsv", import.meta.url), "utf8")
  .trimEnd().split("\n").slice(2).map((line) => line.split("\t"));
const numbers = (s) => s.split(",").map(Number);
const kinds = ["dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"];

// All allocations belong to one call and are freed even if an assertion fails.
function call(width, family, args, input, options = {}) {
  const allocated = [];
  const alloc = (n) => {
    const p = raw.rmw_alloc(n);
    allocated.push([p, n]);
    return p;
  };
  const put = (values) => {
    const p = alloc(values.byteLength);
    new Uint8Array(raw.memory.buffer, p, values.byteLength).set(new Uint8Array(values.buffer));
    return p;
  };
  const Float = width === 8 ? Float64Array : Float32Array;
  const suffix = width === 8 ? "" : "_f32";
  const detail = alloc(104);
  const xs = alloc(Math.max(1, input.length) * width);
  new Float(raw.memory.buffer, xs, input.length).set(input);
  const x = options.nullX ? 0 : xs;
  let n, count, scratchLen, mid;
  switch (family) {
    case "fft":
      n = input.length / 2;
      count = input.length;
      scratchLen = raw.rm_spectralcore_fft_scratch_len(n);
      mid = [n, args[0] === "forward" ? 0 : 1, ["backward", "ortho", "forward"].indexOf(args[1])];
      break;
    case "rfft":
      n = input.length;
      count = 2 * (Math.floor(n / 2) + 1);
      scratchLen = raw.rm_spectralcore_fft_scratch_len(n);
      mid = [n, 0];
      break;
    case "real_transform":
      n = input.length;
      count = n;
      scratchLen = raw.rm_spectralcore_real_scratch_len(n, kinds.indexOf(args[0]));
      mid = [n, kinds.indexOf(args[0]), 0];
      break;
    case "fftn":
    case "transform_axes": {
      n = input.length / 2;
      count = input.length;
      const shape = numbers(args[0]);
      const axes = family === "fftn" ? numbers(args[1]) : args[1].split(",").map((k) => k === "none" ? 0 : k === "fft" ? 1 : 3 + kinds.indexOf(k));
      const sp = put(Uint32Array.from(shape));
      const ap = put(Uint32Array.from(axes));
      scratchLen = raw[`rm_spectralcore_${family}_scratch_len`](sp, shape.length, ap, axes.length);
      mid = [n, sp, shape.length, ap, axes.length, ...(family === "fftn" ? [0] : []), 0];
      break;
    }
    default: throw new Error(family);
  }
  const out = alloc(Math.max(1, count) * width);
  const sentinel = 37;
  new Float(raw.memory.buffer, out, count).fill(sentinel);
  const scratch = alloc(Math.max(1, scratchLen * 2) * width);
  try {
    const status = raw[`rm_spectralcore_${family}${suffix}`](x, ...mid, out,
      options.shortOut ? 0 : (family === "real_transform" ? count : count / 2),
      scratch, scratchLen, detail);
    const result = Array.from(new Float(raw.memory.buffer, out, count));
    const d = new Uint8Array(raw.memory.buffer, detail, 104);
    const name = new TextDecoder().decode(d.subarray(4, 36).subarray(0, d.subarray(4, 36).indexOf(0)));
    return { status, kind: new Int32Array(raw.memory.buffer, detail, 1)[0], name, result };
  } finally {
    for (const [p, nbytes] of allocated.reverse()) raw.rmw_free(p, nbytes);
  }
}

for (const width of [8, 4]) {
  const epsilon = width === 8 ? Number.EPSILON : 2 ** -23;
  for (const [family, tag, factor] of [["fft", "dft", 16], ["rfft", "rfft", 16], ["real_transform", "real_transform", 48], ["fftn", "fftn", 16], ["transform_axes", "mixed", 16]]) {
    test(`raw ${family} fresh oracle at f${width * 8}`, () => {
      const fresh = rows.filter((r) => r[0] === tag);
      assert.ok(fresh.length >= 10);
      for (const row of fresh) {
        const args = row[1].split(";");
        const input = numbers(args[["fft", "fftn", "transform_axes"].includes(family) ? 2 : family === "rfft" ? 0 : 1]);
        const got = call(width, family, args, input);
        const want = numbers(row[2]);
        assert.equal(got.status, 0);
        assert.equal(got.result.length, want.length);
        got.result.forEach((g, i) => assert.ok(Math.abs(g - want[i]) <= factor * epsilon * Number(row[4]), `${family} ${g} ${want[i]}`));
      }
    });
    test(`raw ${family} error map at f${width * 8}`, () => {
      const nd = ["fftn", "transform_axes"].includes(family);
      const args = nd ? ["2", family === "fftn" ? "0" : "dct2"] : family === "fft" ? ["forward", "backward"] : ["dct2"];
      const input = family === "fft" || nd ? [1, 0, 2, 0] : [1, 2];
      for (const [values, options, status, name] of [
        [[NaN, ...input.slice(1)], {}, 1, "x"],
        [input, { shortOut: true }, 2, "out"],
        [input, { nullX: true }, 4, "x"],
        [[], {}, 2, "x"],
      ]) {
        const got = call(width, family, args, values, options);
        assert.deepEqual([got.status, got.kind, got.name], [status, status, name]);
        assert.ok(got.result.every((v) => v === 37), "error changed output");
      }
    });
  }
}
