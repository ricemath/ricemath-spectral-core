// Adapters for fixture helpers whose signatures differ from near().
import { arithmetic, argumentsOf } from './expressions.mjs';

export function customReplayFaults(source, factors) {
  const faults = [];
  let count = 0;
  const check = (family, expression) => {
    count += 1;
    try {
      const used = arithmetic(expression);
      if (!(family in factors)) throw new Error(`unknown fixture family: ${family}`);
      if (used > factors[family]) faults.push(`${family}: ${used} exceeds ${factors[family]} epsilon`);
    } catch (error) { faults.push(error.message); }
  };
  // Ada uses one procedure per fixture group. The FFT procedure dispatches
  // among plain complex, real and variance fixtures in Name branches.
  for (const procedure of source.matchAll(/procedure (Test_\w+_Replay)\b[^;]*?\bis\b([\s\S]*?)end \1;/gi)) {
    const name = procedure[1].toLowerCase();
    const body = procedure[2];
    const aliases = { dft: 'dft_direct', dft_u: 'dft_direct_u', cosine: 'real_transform', mixed: 'transform_axes', axes: 'fftn' };
    for (const call of body.matchAll(/R\.Scale_Limit\s*\(/gi)) {
      const { args } = argumentsOf(body, call.index + call[0].length - 1);
      let family = aliases[name.slice(5, -7)] ?? name.slice(5, -7);
      if (family === 'fft') {
        const branches = [...body.slice(0, call.index).matchAll(/(?:if|elsif) Name = "([a-z_]+)"/g)];
        const tag = branches.at(-1)?.[1];
        family = tag === 'dft_u' ? 'fft_u' : tag === 'rfft' ? 'rfft' : 'fft';
      }
      check(family, args[0]);
    }
  }
  // Excel fixture variants carry the coefficient in their object, not in
  // the assertion. Recover the owning fixture key at each scaled() call.
  const variants = source.indexOf('const VARIANTS:');
  if (variants >= 0) {
    const body = source.slice(variants, source.indexOf('function freqVariant', variants));
    for (const call of body.matchAll(/limit:\s*scaled\s*\(/g)) {
      const keys = [...body.slice(0, call.index).matchAll(/^  ([a-z_]+):/gm)];
      const tag = keys.at(-1)?.[1];
      check(tag === 'mixed' ? 'transform_axes' : tag, argumentsOf(body, call.index + call[0].length - 1).args[0]);
    }
  }
  // Rust PyO3 calls check(got, want, limit, row) within literal match arms.
  // Its complex fixture is deliberately replayed by FFT rather than DFT.
  for (const call of source.matchAll(/\bcheck\s*\(/g)) {
    const { args } = argumentsOf(source, call.index + call[0].length - 1);
    if (args.length !== 4 || !/\beps\b|EPSILON/.test(args[2])) continue;
    const arms = [...source.slice(0, call.index).matchAll(/"(dft|dft_u|rfft|fftfreq)"\s*=>/g)];
    const tag = arms.at(-1)?.[1];
    if (!tag) continue;
    const family = tag === 'dft' ? 'fft' : tag === 'dft_u' ? 'fft_u' : tag;
    check(family, args[2].replace(/(?:f64::EPSILON|eps)|scale/g, '1'));
  }
  // Python and R expose their relative comparisons as helper calls.
  for (const call of source.matchAll(/\b(?:assertLessEqual|expect_lte)\s*\(/g)) {
    const { args } = argumentsOf(source, call.index + call[0].length - 1);
    if (!/polar/i.test(source) || args.length !== 2) continue;
    if (/\(1 \+ abs\(/.test(args[1])) {
      check('polar', args[1].replace(/\(1 \+ abs\(\w+\)\)/g, '1'));
    } else if (/\/ \(1 \+ abs\(r\$value\)\)/.test(args[0])) check('polar', args[1]);
  }
  // Scalar polar assertions in the ABI replays use a component-relative rule.
  // Read the literal coefficient; do not infer it from the test title alone.
  if (/polar/i.test(source)) {
    for (const match of source.matchAll(/(?:<=?|>=?)\s*([\d.eE+-]+)(?:_dp)?\s*\*\s*\(1(?:\.0)?(?:_dp)?\s*\+\s*(?:(?:Math\.)?[Aa]bs|abs)\(/g)) {
      check('polar', match[1]);
    }
  }
  for (const instance of source.matchAll(/package F(32|64) is new Tests \((?:Long_)?Float, "f\d+", ([^;,]+)\);/g)) {
    const width = instance[1];
    const epsilon = width === '32' ? 2 ** -23 : Number.EPSILON;
    const expression = instance[2].replace(/Long_Float \(Float'Epsilon\)/g, String(epsilon));
    count += 1;
    if (arithmetic(expression) > (width === '32' ? factors.polar_f32 * epsilon : factors.polar)) faults.push(`polar f${width}: relative limit exceeds Rust`);
  }
  return { count, faults };
}
