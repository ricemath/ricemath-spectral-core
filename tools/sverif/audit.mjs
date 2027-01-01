// Focused verification audits. Read repository sources, never execution logs.
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { resolve, extname } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { corpusReplayAudit, replayFaults, goReplayFaults, rustReplayFaults } from './bindings.mjs';
import { permittedNames, proseFaults } from './documents.mjs';
import { argumentsOf, coefficient, declarations, thresholdExpressions } from './expressions.mjs';

export const numberPattern = String.raw`(?:\d+(?:\.\d*)?|\.\d+)(?:e[+-]?\d+)?`;
const numbers = (text) => [...text.matchAll(new RegExp(`(?<![\\w.])${numberPattern}(?![\\w.])`, 'gi'))]
  .map((match) => Number(match[0]));

// Keep offsets stable while hiding quoted text and comments from the Rust walk.
export function mask(text) {
  return text.replace(/\/\*[\s\S]*?\*\/|\/\/[^\n]*|"(?:\\.|[^"\\])*"/g,
    (part) => part.replace(/[^\n]/g, ' '));
}

export function balanced(text, start, open = '{', close = '}') {
  let depth = 0;
  for (let i = start; i < text.length; i += 1) {
    if (text[i] === open) depth += 1;
    if (text[i] === close && --depth === 0) return i;
  }
  throw new Error(`unclosed ${open} at ${start}`);
}

export function functions(source) {
  const hidden = mask(source);
  const out = new Map();
  for (const match of hidden.matchAll(/\bfn\s+(\w+)[^{]*\{/g)) {
    const start = match.index + match[0].length - 1;
    const end = balanced(hidden, start);
    out.set(match[1], source.slice(start + 1, end));
  }
  return out;
}

export function reachable(source, name) {
  const all = functions(source);
  const hidden = mask(source);
  const parameters = new Map();
  for (const match of hidden.matchAll(/\bfn\s+(\w+)[^(]*\(/g)) {
    const start = match.index + match[0].length - 1;
    parameters.set(match[1], argumentsOf(source, start).args.map((arg) => arg.trim().split(':')[0]));
  }
  const visit = (current, replacements, stack) => {
    if (stack.has(current)) return '';
    if (!all.has(current)) throw new Error(`missing test or helper: ${current}`);
    let body = all.get(current);
    for (const [key, value] of replacements) body = body.replace(new RegExp(`\\b${key}\\b`, 'g'), `(${value})`);
    let result = body;
    for (const candidate of all.keys()) {
      const pattern = new RegExp(`\\b${candidate}(?:::<[^;]*?>)?\\s*\\(`, 'g');
      for (const match of mask(body).matchAll(pattern)) {
        const { args } = argumentsOf(body, match.index + match[0].length - 1);
        const substitutions = (parameters.get(candidate) ?? []).flatMap((param, i) =>
          /^(factor|tol|tolerance|limit|bound)$/.test(param) && args[i] ? [[param, args[i]]] : []);
        result += '\n' + visit(candidate, substitutions, new Set([...stack, current]));
      }
    }
    return result;
  };
  return visit(name, [], new Set());
}

export function specEntries(text) {
  return text.split('validation:\n')[1].split('  - route:').slice(1).map((entry) => {
    const field = (key) => entry.match(new RegExp(`^    ${key}: "([^"\\n]+)"`, 'm'))?.[1];
    for (const key of ['test', 'limit', 'reason', 'limit_code']) {
      if (!field(key)) throw new Error(`missing validation ${key}`);
    }
    if (field('reason').length <= 40 || !numbers(field('limit')).length) throw new Error('invalid numeric limit or reason');
    return { test: field('test'), limit: field('limit'), anchor: field('limit_code') };
  });
}

// Check every scientific-literal comparison and every literal close argument in
// the test and its local helpers. A matching source anchor alone is insufficient.
export function scalarFaults(body, limits) {
  const faults = [];
  if (/\.abs\(\)\s*>/.test(mask(body))) faults.push('reversed error comparison');
  const names = declarations(mask(body));
  const ceilings = limits.flatMap((limit) => limit.split(';')).map((limit) => ({
    value: Number(limit.trim().match(new RegExp(`^${numberPattern}`, 'i'))?.[0] ?? 0),
    epsilon: /epsilon/.test(limit),
    energy: /energy/.test(limit),
  }));
  const check = (expression, epsilonOverride = false) => {
    try {
      const bound = coefficient(expression, names);
      bound.epsilon ||= epsilonOverride;
      const energy = /\bex\b|energy/.test(expression);
      const allowed = ceilings.filter((limit) => limit.epsilon === bound.epsilon && limit.energy === energy);
      const max = Math.max(0, ...allowed.map((limit) => limit.value));
      if (bound.value > max) faults.push(`${expression} exceeds ${max}${bound.epsilon ? ' epsilon' : ''}`);
    } catch (error) {
      faults.push(`${expression}: ${error.message}`);
    }
  };
  for (const expression of thresholdExpressions(mask(body))) check(expression);
  // Check helper coefficients at every call site, including named constants.
  for (const match of mask(body).matchAll(/\bclose(?:\:\:<[^>]+>)?\s*\(/g)) {
    const { args } = argumentsOf(body, match.index + match[0].length - 1);
    if (args.length === 3) check(args[2], /\brow:|\brow\.scale|\br\.scale/.test(body));
  }
  return [...new Set(faults)];
}

export function documentFaults(path, source, permitted) {
  const faults = proseFaults(path, source, permitted);
  // An example regex in the historical definition of done is not a host path.
  const text = source;
  for (const pattern of [/(?<![\w.])(?:\/home|\/Users|\/data)\/[\w.-]+/g,
    /\b[A-Z]:\\(?:Users|home)\\[^\s]+/g,
    /\b(?:dev-\d{3,}|task\/[a-z0-9][\w/-]+)\b/g]) {
    for (const match of text.matchAll(pattern)) faults.push(`${path}: forbidden machine or branch: ${match[0]}`);
  }
  return faults;
}

export function documentPaths(root, folder = '') {
  const paths = [];
  for (const entry of readdirSync(resolve(root, folder), { withFileTypes: true })) {
    if (entry.name.startsWith('.') || ['target', 'node_modules', 'vendor', '__pycache__', 'alire', 'build', 'out', 'bin', 'obj', 'classes'].includes(entry.name)) continue;
    const path = folder ? `${folder}/${entry.name}` : entry.name;
    if (entry.isDirectory()) paths.push(...documentPaths(root, path));
    else if (entry.isFile() && (/\.(?:md|rst)$/.test(entry.name) || (path.startsWith('docs/') && entry.name.endsWith('.txt')) || (/^(?:src|capi\/src|wasm\/src)\/.+\.rs$/.test(path)))) paths.push(path);
  }
  return paths;
}

export function documentText(root, path) {
  const parts = path.slice(0, -extname(path).length) + '.d';
  if (existsSync(resolve(root, parts))) {
    const result = spawnSync('python3', ['-I', 'tools/parts.py', '--show', path], { cwd: root, encoding: 'utf8' });
    if (result.status !== 0) throw new Error(`cannot join ${path}: ${result.stderr}`);
    return result.stdout;
  }
  const text = readFileSync(resolve(root, path), 'utf8');
  return path.endsWith('.rs') ? [...text.matchAll(/^\s*\/\/[/!]?(.*)$/gm)].map((match) => match[1]).join('\n') : text;
}

export function documentAudit(root) {
  const paths = documentPaths(root);
  if (!paths.length) throw new Error('document corpus is empty');
  const permitted = permittedNames(root);
  const findings = paths.flatMap((path) => documentFaults(path, documentText(root, path), permitted));
  // The owner requires that a style check never blocks a write. Preserve all
  // wording findings in the result, and keep forbidden names and paths fatal.
  const wording = findings.filter((fault) => /: (?:split this|use simple words:)/.test(fault));
  const faults = findings.filter((fault) => !wording.includes(fault));
  return { count: paths.length, faults, wording };
}

export function limitAudit(root) {
  const paths = readdirSync(resolve(root, 'spec')).filter((path) => path.endsWith('.yaml')).map((path) => `spec/${path}`);
  const groups = new Map();
  for (const path of paths) {
    for (const entry of specEntries(readFileSync(resolve(root, path), 'utf8'))) {
      const source = readFileSync(resolve(root, entry.test.split('::')[0]), 'utf8');
      if (!source.includes(entry.anchor)) throw new Error(`${entry.test}: limit code changed`);
      const group = groups.get(entry.test) ?? [];
      group.push(entry.limit);
      groups.set(entry.test, group);
    }
  }
  const faults = [];
  if (!groups.size) throw new Error('spec validation set is empty');
  for (const [test, limits] of groups) {
    const [path, name] = test.split('::');
    const source = readFileSync(resolve(root, path), 'utf8');
    let body = reachable(source, name);
    const constants = [...mask(source).matchAll(/\bconst\s+\w+\s*:\s*f(?:32|64)\s*=\s*[^;]+;/g)].map((m) => m[0]).join('\n');
    body = constants + '\n' + body;
    faults.push(...scalarFaults(body, limits).map((fault) => `${test}: ${fault}`));
  }
  const sources = new Set([...groups.keys()].map((test) => test.split('::')[0]));
  for (const path of sources) {
    const source = readFileSync(resolve(root, path), 'utf8');
    faults.push(...rustReplayFaults(source, path === 'tests/fourier.rs').faults.map((fault) => `${path}: ${fault}`));
  }
  return { count: groups.size, faults };
}

// The fixture contract uses epsilon times the generated row scale. Derive
// these ceilings from the specs, rather than from a binding's duplicate table.
export function bindingFaults(source, rfftFactor = 16) {
  const faults = [...replayFaults(source).faults, ...goReplayFaults(source).faults];
  for (const match of source.matchAll(/run\("rfft",[^\n]*scaled\[T\]\((\d+)\)/g)) {
    if (Number(match[1]) > rfftFactor) faults.push(`cgo rfft factor ${match[1]} exceeds ${rfftFactor}`);
  }
  if (/1e-14\s*\*\s*\(1\s*\+\s*max\(map\(abs/.test(source)) {
    faults.push('polar uses a pooled component bound');
  }
  for (const match of source.matchAll(/relative\[T\]\((\d+)\)/g)) {
    if (Number(match[1]) * Number.EPSILON > 1e-14) faults.push('cgo polar exceeds the Rust relative limit');
  }
  return faults;
}

export function bindingAudit(root) {
  const spec = readFileSync(resolve(root, 'spec/rfft.yaml'), 'utf8');
  const rfftFactor = Number(specEntries(spec)[0].limit.match(/^\d+/)[0]);
  const faults = [];
  for (const path of ['go/cgo/spectralcorecgo_test.go', 'python/pyo3/tests/families.py']) {
    const source = readFileSync(resolve(root, path), 'utf8');
    faults.push(...bindingFaults(source, rfftFactor).map((fault) => `${path}: ${fault}`));
  }
  const corpus = corpusReplayAudit(root, specEntries);
  const native = readFileSync(resolve(root, 'capi/tests/exports.rs'), 'utf8');
  for (const [name, body] of functions(native)) {
    if (!/fresh|oracle/.test(name) || !/\.abs\(\)/.test(body)) continue;
    const family = name.includes('polar') ? 'polar' : name.includes('rfft') ? 'rfft' : body.includes('real_transform') ? 'real_transform' : 'dft_direct';
    const limits = specEntries(readFileSync(resolve(root, `spec/${family}.yaml`), 'utf8')).map((entry) => entry.limit);
    faults.push(...scalarFaults(body, limits).map((fault) => `capi/tests/exports.rs::${name}: ${fault}`));
  }
  return { count: corpus.count, faults: [...faults, ...corpus.faults] };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const mode = process.argv[2];
  if (!['documents', 'bindings', 'limits'].includes(mode)) throw new Error('expected documents, bindings or limits');
  const result = mode === 'documents' ? documentAudit(process.cwd())
    : mode === 'bindings' ? bindingAudit(process.cwd()) : limitAudit(process.cwd());
  if (result.faults.length) {
    console.error(result.faults.join('\n'));
    process.exitCode = 1;
  } else {
    console.log(`${mode}: ${result.count} checked`);
    if (result.wording?.length) console.log(result.wording.join('\n'));
  }
}
