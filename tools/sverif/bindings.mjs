// Compare fixture replay coefficients with the Rust spec family, not a second
// table maintained by a binding. All discovered replay files are inspected.
import { readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { customReplayFaults } from './custom_bindings.mjs';
import { arithmetic, argumentsOf, coefficient, declarations, expand } from './expressions.mjs';

export const fixtureFactors = {
  dft_direct: 8, dft_direct_u: 16, fft: 16, fft_u: 32, rfft: 16,
  real_transform: 48, fftn: 16, transform_axes: 16,
  fftfreq: 4, rfftfreq: 4, polar: 1e-14, polar_f32: 32, hartley: 64, mdct: 64, walsh_hadamard: 8,
};

export function familyOf(source) {
  const text = source.replace(/([a-z])([A-Z])/g, '$1_$2').toLowerCase();
  const aliases = { imdct: 'mdct', dft_u: 'dft_direct_u', dft: 'dft_direct', mixed: 'transform_axes', walsh: 'walsh_hadamard', wht: 'walsh_hadamard', real: 'real_transform' };
  for (const family of Object.keys(fixtureFactors).sort((a, b) => b.length - a.length)) {
    if (new RegExp(`(?<![a-z])${family}(?![a-z])`).test(text)) return family;
  }
  for (const [alias, family] of Object.entries(aliases)) {
    if (new RegExp(`(?<![a-z])${alias}(?![a-z])`).test(text)) return family;
  }
  return null;
}

function numeric(source) {
  return arithmetic(source.replace(/(?:_dp|_sp)\b/gi, '').replace(/\$\w+|\b(?:f32Scale|floatScale)\b/g, '1'));
}

export function replayFaults(source, factors = fixtureFactors) {
  const custom = customReplayFaults(source, factors);
  const branches = branchFactorFaults(source, factors);
  branches.count += custom.count;
  branches.faults.push(...custom.faults);
  const faults = [...branches.faults];
  let count = branches.count;
  // Fresh replay tables are executable constants too. Check both quoted
  // dictionary keys and unquoted JavaScript object keys against the spec.
  for (const match of source.matchAll(/["']?([a-z_]+)["']?\s*:\s*(\d+(?:\.\d+)?)(?=\s*[,}])/g)) {
    if (!(match[1] in factors)) continue;
    count += 1;
    if (Number(match[2]) > factors[match[1]]) faults.push(`${match[1]}: table factor ${match[2]} exceeds ${factors[match[1]]} epsilon`);
  }
  // Raw ABI replays dispatch through (family, fixture tag, factor) tuples.
  for (const match of source.matchAll(/\["([a-z_]+)",\s*"[a-z_]+",\s*(\d+)\]/g)) {
    if (!(match[1] in factors)) throw new Error(`unknown raw family: ${match[1]}`);
    count += 1;
    if (Number(match[2]) > factors[match[1]]) faults.push(`${match[1]}: raw factor ${match[2]} exceeds ${factors[match[1]]} epsilon`);
  }
  // near helpers share a three-argument prefix. Parentheses and arrays in
  // arguments must be balanced; a line regex cannot parse these calls.
  for (const match of source.matchAll(/\b(?:near|Near)\s*\(/g)) {
    const { args } = argumentsOf(source, match.index + match[0].length - 1);
    if (args.length < 4) continue;
    const fortran = /^['"]/.test(args[0]);
    if (fortran && /round trip/i.test(args[0])) continue;
    let factor = args[fortran ? 3 : 2].replace(/^\w+:\s*/, '');
    const table = factor.match(/^(\w+)\.(\w+)$/);
    if (table) {
      const value = declarations(source).get(table[1])?.match(new RegExp(`\\b${table[2]}:\\s*([\\d.]+)`));
      if (value) factor = value[1];
    }
    factor = expand(factor, declarations(source));

    const family = familyOf(args[0]) ?? familyOf(args.at(-1)) ?? familyOf(source.slice(Math.max(0, match.index - 250), match.index));
    if (!family) continue;
    const scale = args[fortran ? 4 : 3];
    // Numeric-scale examples are property checks. Their spec property limits
    // differ from the fixture's generated row-scale error rule.
    if (!/(?:\bscale\b|r\.scale|row\.scale|r\$scale)/i.test(scale ?? '')) continue;
    let value;
    try {
      const rowScale = scale.replace(/(?:r|row)\.scale|r\$scale|\bscale\b/gi, '1');
      value = numeric(factor) * numeric(rowScale);
    } catch (error) { faults.push(`${family}: unresolved fixture bound: ${error.message}`); continue; }
    // Some legacy helpers use f64 epsilon even on f32 results. Normalize that
    // coefficient to the tested width before comparing factors.
    const single = /f32|single|narrow\(|toFloatArray|float/i.test(args.join(' '));
    const normalized = single && value >= 1e6 ? value / (2 ** 29) : value;
    count += 1;
    if (normalized > factors[family]) faults.push(`${family}: ${factor} exceeds ${factors[family]} epsilon`);
  }
  for (const match of source.matchAll(/\brun\("([^"]+)"[^\n]*\bscaled\[T\]\(([^)]+)\)/g)) {
    const family = match[1] === 'dft_u' && /false/.test(match[0]) ? 'dft_direct_u'
      : match[1] === 'dft_u' ? 'fft_u' : familyOf(match[1]);
    if (!family) throw new Error(`unknown fixture family: ${match[1]}`);
    count += 1;
    if (numeric(match[2]) > factors[family]) faults.push(`${family}: ${match[2]} exceeds ${factors[family]} epsilon`);
  }
  for (const match of source.matchAll(/\bdft(U?)Variant\(\s*[^,]+,\s*([^,]+),\s*"([^"]+)"\)/g)) {
    const family = familyOf(match[3]) + (match[1] ? '_u' : '');
    count += 1;
    if (numeric(match[2]) > factors[family]) faults.push(`${family}: variant exceeds ${factors[family]} epsilon`);
  }
  if (/1e-14\s*\*\s*\(1\s*\+\s*Math.max\(\.\.\.e.map/.test(source)) faults.push('polar uses a pooled component bound');
  return { count, faults };
}

export function testPaths(root, folder = '') {
  const out = [];
  for (const entry of readdirSync(resolve(root, folder), { withFileTypes: true })) {
    if (entry.name.startsWith('.') || ['target', 'vendor', 'node_modules', 'generated', '__pycache__', 'bin', 'obj', 'alire', 'out', 'build', 'classes'].includes(entry.name)) continue;
    const path = folder ? `${folder}/${entry.name}` : entry.name;
    if (entry.isDirectory()) out.push(...testPaths(root, path));
    else if (/(?:test|Test|suite|Suite|replay|Replay)/.test(path) && /\.(?:rs|go|py|mjs|js|ts|cs|java|kt|swift|vb|php|R|t|pm|adb|m|c|h|f90)$/.test(path)) out.push(path);
  }
  return out;
}

export function corpusReplayAudit(root, specEntries) {
  const factors = {};
  for (const [family, spec] of Object.entries({ dft_direct: 'dft_direct', fft: 'fft', rfft: 'rfft', real_transform: 'real_transform', fftn: 'fftn', transform_axes: 'transform_axes', hartley: 'hartley', mdct: 'mdct', walsh_hadamard: 'walsh_hadamard', fftfreq: 'fftfreq', rfftfreq: 'rfftfreq' })) {
    const entries = specEntries(readFileSync(resolve(root, `spec/${spec}.yaml`), 'utf8'));
    const epsilon = entries.find((entry) => /^\d+ epsilon/.test(entry.limit));
    if (!epsilon) throw new Error(`${spec}: no fixture limit`);
    factors[family] = Number(epsilon.limit.match(/^\d+/)[0]);
    if (['dft_direct', 'fft'].includes(family)) {
      const variance = epsilon.limit.match(/; (\d+) epsilon scale for variances/);
      if (!variance) throw new Error(`${spec}: no variance factor`);
      factors[`${family}_u`] = Number(variance[1]);
    }
  }
  const polarLimits = specEntries(readFileSync(resolve(root, 'spec/polar.yaml'), 'utf8'));
  factors.polar = Number(polarLimits[0].limit.split(' ')[0]);
  factors.polar_f32 = Number(polarLimits.find((entry) => /epsilon/.test(entry.limit)).limit.split(' ')[0]);
  const paths = testPaths(root).filter((path) => !path.startsWith('tests/') && !path.startsWith('tools/'));
  let count = 0;
  const faults = [];
  for (const path of paths) {
    const source = readFileSync(resolve(root, path), 'utf8');
    const result = replayFaults(source, factors);
    const go = path.endsWith('.go') ? goReplayFaults(source, factors, path === 'go/fourier_test.go') : { count: 0, faults: [] };
    result.count += go.count;
    result.faults.push(...go.faults);
    count += result.count;
    faults.push(...result.faults.map((fault) => `${path}: ${fault}`));
  }
  return { count, files: paths.length, faults };
}

// The native Go port uses scaleTolerance rather than the near convention.
// Locate its fixture family within the same call, not in a nearby test title.
export function goReplayFaults(source, factors = fixtureFactors, fourier = false) {
  const faults = [];
  let count = 0;
  for (const match of source.matchAll(/\b(?:replay|replayFloats)(?:\[T\])?\s*\(/g)) {
    const { args } = argumentsOf(source, match.index + match[0].length - 1);
    const familyArg = args.find((arg) => /^"[a-z_]+"$/.test(arg));
    if (!familyArg) continue;
    let family = familyOf(familyArg);
    if (fourier && family === 'dft_direct') family = 'fft';
    if (fourier && family === 'dft_direct_u') family = 'fft_u';
    const tolerance = args.find((arg) => /scaleTolerance\[T\]/.test(arg));
    if (!tolerance) continue;
    const factor = tolerance.match(/scaleTolerance\[T\]\(t,\s*([^)]*)\)/)?.[1];
    if (!family || !factor) throw new Error(`unresolved Go fixture bound: ${args.join(',')}`);
    count += 1;
    if (numeric(factor) > factors[family]) faults.push(`${family}: ${factor} exceeds ${factors[family]} epsilon`);
  }
  return { count, faults };
}

export function rustReplayFaults(source, fourier = false, factors = fixtureFactors) {
  const faults = [];
  let count = 0;
  const names = declarations(source);
  for (const match of source.matchAll(/for \w+ in common::rows\("([a-z_]+)"\)\s*\{/g)) {
    const begin = match.index + match[0].length - 1;
    // The block parser preserves string offsets while ignoring braces in text.
    let depth = 1;
    let end = begin + 1;
    const hidden = source.replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*/g, (part) => ' '.repeat(part.length));
    for (; end < hidden.length && depth; end += 1) {
      if (hidden[end] === '{') depth += 1;
      if (hidden[end] === '}') depth -= 1;
    }
    if (depth) throw new Error('unclosed fixture loop');
    const body = source.slice(begin + 1, end - 1);
    let family = familyOf(match[1]);
    if (fourier && family === 'dft_direct') family = 'fft';
    if (fourier && family === 'dft_direct_u') family = 'fft_u';
    if (!family) continue;
    for (const call of body.matchAll(/\bclose(?:\:\:<[^>]+>)?\s*\(/g)) {
      const { args } = argumentsOf(body, call.index + call[0].length - 1);
      if (args.length !== 3) throw new Error('unknown fixture helper signature');
      const factor = coefficient(args[2], names).value;
      count += 1;
      if (factor > factors[family]) faults.push(`${family}: ${args[2]} exceeds ${factors[family]} epsilon`);
    }
  }
  for (const call of source.matchAll(/\breplay_trig::<[^>]+>\s*\(/g)) {
    const { args } = argumentsOf(source, call.index + call[0].length - 1);
    const family = familyOf(args[0]);
    if (!family) throw new Error(`unknown trig fixture family: ${args[0]}`);
    const factor = coefficient(args[1], names).value;
    count += 1;
    if (factor > factors[family]) faults.push(`${family}: ${args[1]} exceeds ${factors[family]} epsilon`);
  }
  return { count, faults };
}

export function branchFactorFaults(source, factors = fixtureFactors) {
  const faults = [];
  let count = 0;
  const check = (family, value) => {
    count += 1;
    if (value > factors[family]) faults.push(`${family}: branch factor ${value} exceeds ${factors[family]} epsilon`);
  };
  for (const match of source.matchAll(/(?:if|elif) family == "([a-z_]+)":([^]*?)(?=\n    (?:elif|else)|$)/g)) {
    const factor = match[2].match(/\n        factor = (\d+)/) ?? match[2].match(/\n    factor = (\d+)/);
    if (!factor) continue;
    const family = familyOf(match[1]);
    if (!family) throw new Error(`unknown branch family: ${match[1]}`);
    check(family, Number(factor[1]));
  }
  for (const match of source.matchAll(/factor = (\d+) if "walsh" in family else (\d+)/g)) {
    check('walsh_hadamard', Number(match[1]));
    check('hartley', Number(match[2]));
    check('mdct', Number(match[2]));
  }
  for (const match of source.matchAll(/factor = family(?:\.includes\('walsh'\)| === 'real_transform')\s*\?\s*(\d+)\s*:\s*(\d+)/g)) {
    const real = /real_transform/.test(match[0]);
    check(real ? 'real_transform' : 'walsh_hadamard', Number(match[1]));
    check(real ? 'fft' : 'hartley', Number(match[2]));
  }
  return { count, faults };
}
