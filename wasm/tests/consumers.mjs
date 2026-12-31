// Replay the existing Excel consumers after a JavaScript binding change.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

test('Excel consumers retain the plain wrapper behavior', () => {
  const root = fileURLToPath(new URL('../../', import.meta.url));
  const env = {
    ...process.env,
    RICEMATH_SPECTRAL_CORE_WASM: fileURLToPath(new URL(
      '../../target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm', import.meta.url,
    )),
  };
  // A child test runner must start outside the parent runner's context.
  delete env.NODE_TEST_CONTEXT;
  const output = execFileSync(process.execPath, [
    '--experimental-strip-types', '--test', '--test-reporter=tap',
    'excel/tests/dispatch.test.ts',
    'excel/tests/replay.test.ts',
    'excel/tests/new.test.ts',
  ], { cwd: root, env, encoding: 'utf8' });
  assert.match(output, /# pass [1-9]\d*\b/);
  assert.match(output, /# fail 0\b/);
  console.log(output.match(/# pass \d+/)[0]);
});
