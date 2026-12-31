// Run the affected Python modules through the focused test launcher.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import assert from 'node:assert/strict';

const root = fileURLToPath(new URL('../', import.meta.url));
test('Python number forms and existing package fixtures', () => {
  const result = spawnSync('python3', ['-m', 'unittest', 'tests.test_number_forms', 'tests.test_package'], {
    cwd: `${root}/python`,
    env: { ...process.env, PYRMATHSPECTRALCORE_LIB: `${root}/target/release/libricemath_spectral_core_capi.so` },
    encoding: 'utf8',
    timeout: 55000,
  });
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr.replace(/^  File .*\n/gm, "")}`);
});
