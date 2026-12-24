// Package test: npm pack, offline install in a new folder, then load the module and call init().
// Run after wasm/build-npm.sh: node --test wasm/tests/package.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readdirSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const pkgDir = fileURLToPath(new URL('../js/', import.meta.url));

test('the packed package installs offline and loads', async () => {
  const out = mkdtempSync(join(tmpdir(), 'sc-pack-'));
  execFileSync('npm', ['pack', '--pack-destination', out, '--silent'], { cwd: pkgDir });
  const tgz = readdirSync(out).find((f) => f.endsWith('.tgz'));
  assert.ok(tgz, 'npm pack made no tarball');
  const app = mkdtempSync(join(tmpdir(), 'sc-app-'));
  execFileSync('npm', ['init', '-y'], { cwd: app, stdio: 'ignore' });
  execFileSync('npm', ['install', '--offline', '--ignore-scripts', join(out, tgz)], { cwd: app, stdio: 'ignore' });
  const root = join(app, 'node_modules', '@ricemath', 'spectral-core');
  for (const f of ['index.js', 'index.d.ts', 'spectral_core.wasm', 'LICENSE-MIT', 'LICENSE-APACHE']) {
    assert.ok(existsSync(join(root, f)), `${f} is missing from the package`);
  }
  const sc = await import(pathToFileURL(join(root, 'index.js')).href);
  await sc.init();
  assert.equal(typeof sc.fft, 'function');
});
