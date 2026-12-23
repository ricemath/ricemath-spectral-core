// Build tool of the Excel add-in. Node standard library only.
// Commands: functions-json [--check] [--src DIR], check-manifest [--file PATH], build OUT.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const excelDir = path.resolve(here, "..");
const repo = path.resolve(excelDir, "..");
const WASM_NAME = "ricemath_spectral_core_wasm.wasm";

function fail(message) {
  process.stderr.write(`addin: ${message}\n`);
  process.exit(1);
}

function option(args, name) {
  const i = args.indexOf(name);
  if (i < 0) return undefined;
  const v = args[i + 1];
  if (v === undefined) fail(`${name} needs a value`);
  return v;
}

/** Splits a JSDoc block into its description and its tags. */
function parseDoc(raw, name) {
  const lines = raw
    .split("\n")
    .map((l) => l.replace(/^\s*\*? ?/, "").trimEnd())
    .filter((l, i, a) => !(l === "" && (i === 0 || i === a.length - 1)));
  const description = [];
  const tags = [];
  for (const line of lines) {
    const m = /^@(\w+)\s*(.*)$/.exec(line);
    if (m) tags.push({ tag: m[1], text: m[2] });
    else if (tags.length > 0) {
      const last = tags[tags.length - 1];
      last.text = `${last.text} ${line.trim()}`.trim();
    } else description.push(line.trim());
  }
  const text = description.join(" ").trim();
  if (text === "") fail(`function ${name} has no description`);
  return { description: text, tags };
}

function typeOf(annotation) {
  const t = annotation.replace(/\s+/g, "");
  if (t === "number") return { type: "number", dimensionality: "scalar" };
  if (t === "Range" || t === "number[][]") return { type: "number", dimensionality: "matrix" };
  return fail(`type ${annotation} has no custom function form`);
}

/** Parses the @customfunction blocks of the given TypeScript source texts. */
export function parseFunctions(sources) {
  const found = [];
  const block =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\):\s*([^{]+?)\s*\{/g;
  for (const source of sources) {
    for (const m of source.matchAll(block)) {
      if (!m[1].includes("@customfunction")) continue;
      const [, raw, name, params, result] = m;
      const doc = parseDoc(raw, name);
      const docParams = new Map();
      for (const t of doc.tags) {
        if (t.tag !== "param") continue;
        const pm = /^(\w+)\s*(.*)$/.exec(t.text);
        if (!pm || pm[2] === "") fail(`function ${name} has a @param without text`);
        docParams.set(pm[1], pm[2]);
      }
      const parameters = [];
      const list = params
        .split(",")
        .map((s) => s.trim())
        .filter((s) => s !== "");
      for (const p of list) {
        const pm = /^(\w+):\s*(.+)$/s.exec(p);
        if (!pm) fail(`function ${name}: parameter ${p} has no type`);
        const text = docParams.get(pm[1]);
        if (text === undefined) fail(`function ${name} has no @param for ${pm[1]}`);
        parameters.push({ name: pm[1], description: text, ...typeOf(pm[2]) });
      }
      found.push({
        id: name,
        name,
        description: doc.description,
        parameters,
        result: typeOf(result),
      });
    }
  }
  return found;
}

function render(functions) {
  const ordered = functions.map((f) => ({
    id: f.id,
    name: f.name,
    description: f.description,
    parameters: f.parameters.map((p) => ({
      name: p.name,
      description: p.description,
      type: p.type,
      dimensionality: p.dimensionality,
    })),
    result: { type: f.result.type, dimensionality: f.result.dimensionality },
  }));
  return `${JSON.stringify({ functions: ordered }, null, 2)}\n`;
}

function functionsJson(args) {
  const srcDir = path.resolve(option(args, "--src") ?? path.join(excelDir, "src"));
  const files = readdirSync(srcDir)
    .filter((f) => f.endsWith(".ts"))
    .sort();
  const functions = parseFunctions(files.map((f) => readFileSync(path.join(srcDir, f), "utf8")));
  if (functions.length === 0) fail("no @customfunction block found");
  const text = render(functions);
  const target = path.join(excelDir, "generated", "functions.json");
  if (!args.includes("--check")) {
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, text);
    return;
  }
  if (!existsSync(target)) fail("excel/generated/functions.json does not exist");
  const old = readFileSync(target, "utf8");
  if (old === text) return;
  const a = old.split("\n");
  const b = text.split("\n");
  let line = 0;
  while (line < a.length && a[line] === b[line]) line += 1;
  let named = "";
  try {
    const oldF = JSON.parse(old).functions;
    const newF = JSON.parse(text).functions;
    const hit =
      newF.find((f, i) => JSON.stringify(f) !== JSON.stringify(oldF[i])) ?? oldF[newF.length];
    if (hit) named = ` (function ${hit.name})`;
  } catch {
    named = "";
  }
  fail(
    `functions.json is out of date at line ${String(line + 1)}${named}: ` +
      `expected ${JSON.stringify(b[line])}, found ${JSON.stringify(a[line])}`,
  );
}

/** The files that the build writes, by URL path. */
const BUILD_FILES = new Set([
  "/functions.html",
  "/functions.json",
  "/manifest.xml",
  `/${WASM_NAME}`,
  "/excel/src/register.js",
]);

function checkWellFormed(xml) {
  const stack = [];
  const tag = /<(\/?)([A-Za-z][\w:.-]*)((?:"[^"]*"|'[^']*'|[^>"'])*?)(\/?)>/g;
  const bare = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  let count = 0;
  for (const m of bare.matchAll(tag)) {
    count += 1;
    if (m[4] === "/") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed at </${m[2]}>`);
  }
  if (stack.length > 0 || count === 0) fail("manifest is not well formed");
}

function checkManifest(args) {
  const file = path.resolve(option(args, "--file") ?? path.join(excelDir, "manifest.xml"));
  if (!existsSync(file)) fail(`manifest ${file} does not exist`);
  const xml = readFileSync(file, "utf8");
  checkWellFormed(xml);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail(`manifest Id ${JSON.stringify(id)} is not a GUID`);
  }
  const ns = /id="Functions\.Namespace"\s+DefaultValue="([^"]*)"/.exec(xml)?.[1];
  if (ns !== "SPECTRALCORE") fail(`manifest namespace is ${JSON.stringify(ns)}, not SPECTRALCORE`);
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const pkg = JSON.parse(readFileSync(path.join(excelDir, "package.json"), "utf8"));
  if (version !== `${pkg.version}.0`) fail(`manifest Version ${version} is not ${pkg.version}.0`);
  for (const m of xml.matchAll(/DefaultValue="(https?:\/\/[^"]*)"/g)) {
    const p = new URL(m[1]).pathname;
    if (!BUILD_FILES.has(p)) fail(`manifest resource ${m[1]} is not a file that the build writes`);
  }
}

function run(cmd, cmdArgs) {
  const r = spawnSync(cmd, cmdArgs, { stdio: "inherit", cwd: repo });
  if (r.error || r.status !== 0) fail(`${cmd} failed`);
}

function build(args) {
  const outArg = args[0];
  if (outArg === undefined) fail("build needs an output directory");
  const out = path.resolve(outArg);
  const manifest = path.join(excelDir, "manifest.xml");
  const page = path.join(excelDir, "src", "functions.html");
  const json = path.join(excelDir, "generated", "functions.json");
  for (const f of [manifest, page, json]) if (!existsSync(f)) fail(`${f} is missing`);
  mkdirSync(out, { recursive: true });
  run("tsc", [
    ...["-p", path.join(excelDir, "tsconfig.json")],
    ...["--noEmit", "false", "--outDir", out, "--rootDir", repo],
    ...["--declaration", "false", "--allowImportingTsExtensions", "false"],
  ]);
  const wrapperOut = path.join(out, "wasm", "js");
  mkdirSync(wrapperOut, { recursive: true });
  copyFileSync(path.join(repo, "wasm", "js", "index.js"), path.join(wrapperOut, "index.js"));
  const wasm =
    process.env.RICEMATH_SPECTRAL_CORE_WASM ??
    path.join(repo, "target", "wasm32-unknown-unknown", "release", WASM_NAME);
  if (existsSync(wasm)) copyFileSync(wasm, path.join(out, WASM_NAME));
  else process.stdout.write(`addin: ${WASM_NAME} is not built; the module is not copied\n`);
  copyFileSync(page, path.join(out, "functions.html"));
  copyFileSync(json, path.join(out, "functions.json"));
  copyFileSync(manifest, path.join(out, "manifest.xml"));
}

const [command, ...rest] = process.argv.slice(2);
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (command === "functions-json") functionsJson(rest);
  else if (command === "check-manifest") checkManifest(rest);
  else if (command === "build") build(rest);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
}
