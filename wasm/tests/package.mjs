// Package test: pack offline, unpack in a clean consumer, then run the npm page examples.
// Run after wasm/build-npm.sh: node --test wasm/tests/package.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const pkgDir = fileURLToPath(new URL('../js/', import.meta.url));
const page = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');

test('npm page Node examples run from a clean installed package', () => {
  const out = mkdtempSync(join(tmpdir(), 'sc-pack-'));
  const env = { ...process.env, npm_config_cache: join(out, 'npm-cache'), npm_config_offline: 'true' };
  execFileSync('npm', ['pack', '--pack-destination', out, '--silent'], { cwd: pkgDir, env });
  const tgz = readdirSync(out).find((f) => f.endsWith('.tgz'));
  assert.ok(tgz, 'npm pack made no tarball');

  const app = mkdtempSync(join(tmpdir(), 'sc-app-'));
  const root = join(app, 'node_modules', '@ricemath', 'spectral-core');
  mkdirSync(root, { recursive: true });
  execFileSync('tar', ['-xzf', join(out, tgz), '--strip-components=1', '-C', root]);
  for (const f of ['index.js', 'index.d.ts', 'spectral_core.wasm', 'LICENSE-MIT', 'LICENSE-APACHE']) {
    assert.ok(readFileSync(join(root, f)).byteLength > 0, `${f} is missing from the package`);
  }

  const fences = [...page.matchAll(/```([\w-]*)\n([\s\S]*?)\n```/g)];
  let examples = 0;
  for (let i = 0; i < fences.length; i += 1) {
    if (fences[i][1] !== 'js' && fences[i][1] !== 'javascript') continue;
    const before = page.slice(0, fences[i].index).trimEnd().split('\n').at(-1) ?? '';
    if (/browser|web page/i.test(before)) continue;
    const next = fences[i + 1];
    const between = page.slice(fences[i].index + fences[i][0].length, next?.index ?? page.length);
    assert.match(between, /output/i, `Node example ${examples + 1} has no output block`);
    assert.equal(next?.[1], 'text', `Node example ${examples + 1} has no text output block`);

    const script = join(app, `example-${examples + 1}.mjs`);
    writeFileSync(script, fences[i][2]);
    const actual = execFileSync('node', [script], { cwd: app, encoding: 'utf8' }).trim();
    const expected = next[2].trim();
    const compact = (s) => s.replace(/\s+/g, ' ').trim();
    assert.equal(compact(actual), compact(expected), `Node example ${examples + 1} output`);
    examples += 1;
  }
  assert.ok(examples > 0, 'README has no Node examples');
  console.log(`Ran ${examples} Node example(s); skipped browser-only examples.`);
});
