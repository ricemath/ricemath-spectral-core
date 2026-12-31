// Run the affected Python modules through the focused test launcher.
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const root = fileURLToPath(new URL('../', import.meta.url));
test('Python number forms and existing package fixtures', () => {
  const result = spawnSync('python3', ['-m', 'unittest', 'tests.test_number_forms', 'tests.test_package'], {
    cwd: `${root}/python`,
    env: { ...process.env, PYRMATHSPECTRALCORE_LIB: `${root}/target/release/libricemath_spectral_core_capi.so` },
    encoding: 'utf8',
    timeout: 55000,
  });
  const detail = result.stderr.split("\n").filter(line =>
    /^(ERROR:|FAIL:|[A-Za-z]+Error:|Ran |FAILED)/.test(line)).join(" | ");
  if (result.status !== 0) {
    console.error(detail.split(" | ").map(line => line.slice(0, 180)).join("\n"));
    process.exit(1);
  }
});
