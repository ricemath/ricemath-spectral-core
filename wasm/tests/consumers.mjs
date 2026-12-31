// Replay the existing Excel consumers after a JavaScript binding change.
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

test('Excel consumers retain the plain wrapper behavior', () => {
  const root = fileURLToPath(new URL('../../', import.meta.url));
  execFileSync(process.execPath, [
    '--experimental-strip-types', '--test',
    'excel/tests/dispatch.test.ts',
    'excel/tests/replay.test.ts',
    'excel/tests/new.test.ts',
  ], {
    cwd: root,
    env: {
      ...process.env,
      RICEMATH_SPECTRAL_CORE_WASM: fileURLToPath(new URL(
        '../../target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm', import.meta.url,
      )),
    },
    stdio: 'inherit',
  });
});
