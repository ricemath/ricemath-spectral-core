import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { table } from "../examples/example.ts";

const DOC = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
const SOURCE = readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8");
const MARKER = "<!-- expected output of excel/examples/example.ts -->";

function block(after: number, fence: string): string {
  const start = DOC.indexOf("```" + fence + "\n", after);
  assert.notEqual(start, -1, `no ${fence} block`);
  const from = start + fence.length + 4;
  return DOC.slice(from, DOC.indexOf("\n```", from));
}

await test("the example output equals the block after the marker", async (): Promise<void> => {
  const path = process.env.RICEMATH_SPECTRAL_CORE_WASM;
  assert.ok(path !== undefined && path !== "", "RICEMATH_SPECTRAL_CORE_WASM is not set");
  const marker = DOC.indexOf(MARKER);
  assert.notEqual(marker, -1, "marker is missing");
  const expected = block(marker, "text").split("\n");
  const actual = (await table(path)).split("\n");
  assert.ok(actual.length > 6, "the example gave no table");
  for (let i = 0; i < Math.max(expected.length, actual.length); i++) {
    assert.equal(actual[i], expected[i], `output line ${String(i + 1)} differs`);
  }
});

await test("the ts block equals the source", (): void => {
  assert.equal(block(DOC.indexOf(MARKER), "ts") + "\n", SOURCE);
});

await test("the document names every id of functions.json", (): void => {
  const json = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(json.functions.length > 0);
  for (const f of json.functions) {
    assert.ok(DOC.includes(`SPECTRALCORE.${f.id}\``), `${f.id} is not in docs/excel.md`);
  }
});

await test("the document has its sections, install steps and no TODO", (): void => {
  for (const h of ["Install", "Functions", "Errors", "How it works", "Technical notes"]) {
    assert.ok(DOC.includes(`\n## ${h}\n`), `section ${h} is missing`);
  }
  assert.ok(DOC.includes("\n### Lint and tests\n"));
  assert.ok(DOC.includes("\n## Example\n"));
  assert.match(DOC, /Do these steps by hand/);
  assert.ok(!DOC.includes("TODO"));
});
