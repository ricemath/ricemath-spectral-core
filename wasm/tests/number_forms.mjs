// Number forms: shared-table coverage, example parity and conversion boundaries.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import * as sc from '../js/index.js';

const rows = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8')
  .trimEnd().split('\n').slice(1).map((line) => line.split('\t'));

test('each listed form has a typed JavaScript export', () => {
  const types = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
  for (const [, name, , f32, , ratio, integer] of rows) {
    for (const [form, suffix] of [[f32, 'F32'], [ratio, 'Ratio'], [integer, 'Ratio']]) {
      const js = `${sc.functions[name]}${suffix}`;
      if (form === '-') {
        if (sc.functions[name]) assert.equal(sc[js], undefined, js);
      } else {
        assert.equal(typeof sc[js], 'function', js);
        assert.match(types, new RegExp(`export (function|const) ${js}\\b`));
      }
    }
  }
});
