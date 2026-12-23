// Flat ESLint config. The lint tools sit on the host under one npm prefix.
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const tools =
  process.env.RICEMATH_JS_TOOLS ?? path.join(homedir(), '.local/share/ricemath-js-tools');
const req = createRequire(path.join(tools, 'package.json'));
const tseslint = req('typescript-eslint');
const ts = req('typescript');

const here = path.dirname(fileURLToPath(import.meta.url));
const configPath = path.join(here, 'tsconfig.json');
const parsed = ts.getParsedCommandLineOfConfigFile(
  configPath,
  {},
  { ...ts.sys, onUnRecoverableConfigFileDiagnostic: () => undefined },
);
const options = { ...parsed.options, noEmit: true };
const nodeTypes = path.join(tools, 'node_modules/@types');
if (ts.sys.directoryExists(path.join(nodeTypes, 'node'))) {
  options.types = ['node'];
  options.typeRoots = [nodeTypes];
}
// One program for the sources and the tests, so there is no limit on the file count.
const tests = ts.sys.readDirectory(path.join(here, 'tests'), ['.ts'], undefined, ['**/*.ts']);
const program = ts.createProgram([...parsed.fileNames, ...tests], options);

export default tseslint.config(
  { ignores: ['**/*.mjs'] },
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    files: [path.join(here, 'src/**/*.ts'), path.join(here, 'tests/**/*.ts')],
    languageOptions: { parserOptions: { programs: [program] } },
    rules: {
      'no-warning-comments': 'error',
      '@typescript-eslint/explicit-function-return-type': 'error',
      'max-lines-per-function': ['error', 80],
      complexity: ['error', 20],
    },
  },
);
