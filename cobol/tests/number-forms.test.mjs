// Check the C name coverage and the existing COBOL fixture calls.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const cwd = fileURLToPath(new URL('../../', import.meta.url));

function run(...args) {
  const result = spawnSync('python3', ['-I', ...args], {
    cwd,
    encoding: 'utf8',
    timeout: 55_000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

test('COBOL generated calls match the supported C forms', () => {
  assert.match(run('cobol/generate.py', '--check'), /copybooks match/);
  assert.match(run('cobol/tests/check.py', '--coverage-only'), /number forms have documented reasons/);
});

test('COBOL native calls still match the C library and fixtures', () => {
  assert.match(run('cobol/tests/check.py'), /COBOL PASS:/);
});
