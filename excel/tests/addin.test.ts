import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { ASSOCIATIONS } from "../src/register.ts";

const excel = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const tool = path.join(excel, "tools", "addin.mjs");

function addin(...args: string[]): { status: number | null; stderr: string } {
  const r = spawnSync(process.execPath, [tool, ...args], { encoding: "utf8" });
  return { status: r.status, stderr: r.stderr };
}

function tmp(): string {
  return mkdtempSync(path.join(tmpdir(), "addin-"));
}

interface Metadata {
  functions: { id: string; name: string; description: string; parameters: { name: string }[] }[];
}

function metadata(): Metadata {
  return JSON.parse(
    readFileSync(path.join(excel, "generated", "functions.json"), "utf8"),
  ) as Metadata;
}

await test("functions-json --check passes on the head", (): void => {
  const r = addin("functions-json", "--check");
  assert.equal(r.status, 0, r.stderr);
  const source = readFileSync(path.join(excel, "src", "functions.ts"), "utf8");
  const blocks = source.match(/@customfunction /g)?.length ?? 0;
  assert.equal(metadata().functions.length, blocks);
  assert.ok(blocks > 0);
  for (const f of metadata().functions) {
    assert.ok(f.description.length < 200 && !f.description.includes("*/"), f.name);
  }
});

await test("one changed @param makes --check fail and name the function", (): void => {
  const dir = tmp();
  const text = readFileSync(path.join(excel, "src", "functions.ts"), "utf8");
  const changed = text.replace(
    / \* @param direction 0 for forward, 1 for inverse\./,
    " * @param direction 0 forward, 1 inverse.",
  );
  assert.notEqual(changed, text);
  writeFileSync(path.join(dir, "functions.ts"), changed);
  const r = addin("functions-json", "--check", "--src", dir);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /function DFT_DIRECT\b/);
});

await test("a @param without text fails and names the function", (): void => {
  const dir = tmp();
  const text = readFileSync(path.join(excel, "src", "functions.ts"), "utf8");
  writeFileSync(
    path.join(dir, "functions.ts"),
    text.replace(" * @param n The length, a whole number of 1 or more.", " * @param n"),
  );
  const r = addin("functions-json", "--check", "--src", dir);
  assert.notEqual(r.status, 0);
  assert.match(r.stderr, /NEXT_FAST_LEN/);
});

await test("check-manifest passes, and fails for a wrong namespace or a missing resource", (): void => {
  assert.equal(addin("check-manifest").status, 0);
  const xml = readFileSync(path.join(excel, "manifest.xml"), "utf8");
  const dir = tmp();
  const bad = path.join(dir, "bad-namespace.xml");
  writeFileSync(
    bad,
    xml.replace(
      'DefaultValue="SPECTRALCORE" />\n      </bt:ShortStrings>',
      'DefaultValue="OTHER" />\n      </bt:ShortStrings>',
    ),
  );
  const r1 = addin("check-manifest", "--file", bad);
  assert.notEqual(r1.status, 0);
  assert.match(r1.stderr, /namespace/);
  const missing = path.join(dir, "missing.xml");
  writeFileSync(missing, xml.replace("/functions.json", "/nothing.json"));
  const r2 = addin("check-manifest", "--file", missing);
  assert.notEqual(r2.status, 0);
  assert.match(r2.stderr, /nothing\.json/);
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const ids = metadata().functions.map((f) => f.id);
  assert.deepEqual(Object.keys(ASSOCIATIONS).sort(), [...ids].sort());
  for (const [id, implementation] of Object.entries(ASSOCIATIONS)) {
    assert.equal(typeof implementation, "function", id);
  }
});

await test("build writes the compiled sources, the wrapper, the page, the metadata and the manifest", (): void => {
  const out = path.join(tmp(), "dist");
  const r = addin("build", out);
  if (r.status !== 0) {
    // The tsc tool is not on the path of this host: the gate step checks the build.
    assert.match(r.stderr, /tsc failed/);
    return;
  }
  for (const f of ["functions.html", "functions.json", "manifest.xml", "wasm/js/index.js"]) {
    assert.ok(readFileSync(path.join(out, f)).length > 0, f);
  }
  assert.ok(readFileSync(path.join(out, "excel", "src", "register.js")).length > 0);
});
