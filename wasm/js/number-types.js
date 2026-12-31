// Shared conversions for the generated JavaScript number forms.
import { SpectralError } from './index.js';

/** @param {string} name @param {string} reason @returns {never} */
function invalid(name, reason) {
  throw new SpectralError('invalid-input', name, reason);
}

/** @param {unknown} value @param {string} name @returns {bigint} */
function integer(value, name) {
  if (typeof value !== 'bigint' || value < -(1n << 63n) || value >= (1n << 63n)) {
    return invalid(name, 'must be a signed 64-bit bigint');
  }
  return value;
}

/** Round a ratio once, with ties to even. Both parts have at most 64 bits.
 * @param {bigint} num @param {bigint} den @returns {number}
 */
function quotient(num, den) {
  if (num === 0n) return 0;
  const sign = (num < 0n) !== (den < 0n) ? -1 : 1;
  const n = num < 0n ? -num : num;
  const d = den < 0n ? -den : den;
  let exponent = n.toString(2).length - d.toString(2).length;
  if (exponent >= 0 ? n < (d << BigInt(exponent)) : (n << BigInt(-exponent)) < d) {
    exponent -= 1;
  }
  const shift = 52 - exponent;
  const a = shift >= 0 ? n << BigInt(shift) : n;
  const b = shift >= 0 ? d : d << BigInt(-shift);
  let q = a / b;
  const rest = a % b;
  if (2n * rest > b || (2n * rest === b && q % 2n !== 0n)) q += 1n;
  return sign * Number(q) * 2 ** (exponent - 52);
}

/** @param {unknown} value @param {string} name @returns {number} */
function ratio(value, name) {
  if (typeof value === 'bigint') {
    const n = integer(value, name);
    const f = Number(n);
    if (BigInt(f) !== n) return invalid(name, 'integer must be exactly representable as a number');
    return f;
  }
  if (value === null || typeof value !== 'object' || !('num' in value) || !('den' in value)) {
    return invalid(name, 'must be a bigint or a ratio with bigint parts');
  }
  const n = integer(value.num, name);
  const d = integer(value.den, name);
  if (d === 0n) return invalid(name, 'denominator must not be zero');
  return quotient(n, d);
}

/** @param {unknown} value @param {string} name @returns {number} */
function single(value, name) {
  if (typeof value !== 'number') return invalid(name, 'must be a number');
  const rounded = Math.fround(value);
  if (!Number.isFinite(rounded)) {
    throw new SpectralError('overflow', name, 'must be finite and in the range of f32');
  }
  return rounded;
}

/** @param {unknown} value @param {string} name
 * @param {(v: unknown, name: string) => number} convert @returns {number[]}
 */
function list(value, name, convert) {
  if (value === null || typeof value !== 'object' || !('length' in value)) {
    return invalid(name, 'must be an array or a typed array');
  }
  return Array.from(/** @type {ArrayLike<unknown>} */ (value), (v) => convert(v, name));
}

/** Round every real result, retaining the structure of uncertainty and polar results.
 * @param {any} value @returns {any}
 */
function result(value) {
  if (typeof value === 'number') return single(value, 'result');
  if (ArrayBuffer.isView(value)) {
    return Float32Array.from(/** @type {Float64Array} */ (value), (v) => single(v, 'result'));
  }
  return Object.fromEntries(Object.entries(value).map(([key, v]) => [key, result(v)]));
}

/** Build one form without changing sizes, selectors or the caller's arrays.
 * @param {() => (...args: any[]) => any} plain @param {string} mode @param {string} layout
 * @returns {(...args: any[]) => any}
 */
export function numberForm(plain, mode, layout) {
  return (...args) => {
    const convert = mode === 'f32' ? single : ratio;
    if (layout === 'frequency') {
      args[1] = convert(args[1] === undefined ? 1 : args[1], 'spacing');
    } else if (layout === 'polar') {
      args[0] = list(args[0], 'value', convert);
      args[1] = list(args[1], 'variance', convert);
    } else {
      args[0] = list(args[0], 'x', convert);
      if (args[1] !== undefined) {
        const options = { ...args[1] };
        if (mode === 'ratio' && options.stdDev !== undefined) {
          return invalid('stdDev', 'this form takes no stdDev');
        }
        for (const name of ['window', 'stdDev']) {
          if (options[name] !== undefined) {
            options[name] = typeof options[name] === 'number'
              ? convert(options[name], name) : list(options[name], name, convert);
          }
        }
        args[1] = options;
      }
    }
    const value = plain()(...args);
    return mode === 'f32' ? result(value) : value;
  };
}
