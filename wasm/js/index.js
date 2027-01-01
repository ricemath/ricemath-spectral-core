// @ricemath/spectral-core: Fourier, cosine and sine transforms with exact output uncertainties.
// The code calls plain WebAssembly exports (no wasm-bindgen). Each call gives its memory back
// before it returns, also when it throws.

/** @type {WebAssembly.Exports | undefined} */
let wasm;

const KINDS = ['invalid-input', 'length', 'overflow', 'null-pointer', 'internal'];
const DIRECTIONS = ['forward', 'inverse'];
const NORMS = ['backward', 'ortho', 'forward'];
const REAL_KINDS = [
  'dct1', 'dct2', 'dct3', 'dct4', 'dst1', 'dst2', 'dst3', 'dst4',
  'dct5', 'dct6', 'dct7', 'dct8', 'dst5', 'dst6', 'dst7', 'dst8',
];
const WALSH_ORDERS = ['natural', 'sequency'];
const AXIS_KINDS = ['none', 'fft', 'ifft', ...REAL_KINDS.slice(0, 8)];
const DETAIL_BYTES = 104;

/** Maps each Rust function to its JavaScript function. */
export const functions = Object.freeze({
  dft_direct: 'dftDirect',
  fft: 'fft',
  rfft: 'rfft',
  irfft: 'irfft',
  real_transform: 'realTransform',
  inverse_real_transform: 'inverseRealTransform',
  rfftn: 'rfftn',
  irfftn: 'irfftn',
  hartley: 'hartley',
  inverse_hartley: 'inverseHartley',
  mdct: 'mdct',
  imdct: 'imdct',
  walsh_hadamard: 'walshHadamard',
  inverse_walsh_hadamard: 'inverseWalshHadamard',
  fftn: 'fftn',
  fftfreq: 'fftfreq',
  rfftfreq: 'rfftfreq',
  fftshift: 'fftshift',
  ifftshift: 'ifftshift',
  transform_axes: 'transformAxes',
  fft_batch: 'fftBatch',
  next_fast_len: 'nextFastLen',
  polar: 'polar',
});

/** The error of a call: the kind, the name of the argument and the reason. */
export class SpectralError extends Error {
  /**
   * @param {string} kind
   * @param {string} argument
   * @param {string} reason
   */
  constructor(kind, argument, reason) {
    super(argument === '' ? reason : `${argument}: ${reason}`);
    this.name = 'SpectralError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** @param {string} s */
function camel(s) {
  return s.replace(/_([a-z0-9])/g, (_m, c) => String(c).toUpperCase());
}

/** @returns {Record<string, any>} */
function ex() {
  if (wasm === undefined) {
    throw new SpectralError('internal', '', 'call init() first');
  }
  return /** @type {Record<string, any>} */ (/** @type {unknown} */ (wasm));
}

/**
 * Loads the module. Give bytes, a compiled module, a Response, or a URL; with none, the file next
 * to this module is fetched.
 * @param {BufferSource | WebAssembly.Module | Response | URL | string} [source]
 * @returns {Promise<void>}
 */
export async function init(source) {
  if (wasm !== undefined) {
    return;
  }
  let module;
  if (source instanceof WebAssembly.Module) {
    module = source;
  } else if (source === undefined || typeof source === 'string' || source instanceof URL) {
    module = await WebAssembly.compileStreaming(
      fetch(source === undefined ? new URL('./spectral_core.wasm', import.meta.url) : source),
    );
  } else if (typeof Response !== 'undefined' && source instanceof Response) {
    module = await WebAssembly.compileStreaming(source);
  } else {
    module = await WebAssembly.compile(/** @type {BufferSource} */ (source));
  }
  wasm = (await WebAssembly.instantiate(module, {})).exports;
}

/** @typedef {{ptr: number, bytes: number}} Block */

/**
 * @template T
 * @param {(a: Arena) => T} body
 * @returns {T}
 */
function session(body) {
  const a = new Arena();
  try {
    return body(a);
  } finally {
    a.release();
  }
}

class Arena {
  constructor() {
    /** @type {Block[]} */
    this.blocks = [];
    this.detail = this.alloc(DETAIL_BYTES);
  }

  /** @param {number} bytes */
  alloc(bytes) {
    const ptr = bytes === 0 ? 0 : ex().rmw_alloc(bytes);
    if (bytes !== 0 && ptr === 0) {
      throw new SpectralError('overflow', '', 'out of memory');
    }
    const b = { ptr, bytes };
    this.blocks.push(b);
    return b;
  }

  release() {
    for (const b of this.blocks) {
      ex().rmw_free(b.ptr, b.bytes);
    }
    this.blocks = [];
  }

  /** @param {Block} b @param {number} n */
  f64(b, n) {
    return new Float64Array(/** @type {WebAssembly.Memory} */ (ex().memory).buffer, b.ptr, n);
  }

  /** @param {Block} b @param {number} n */
  u32(b, n) {
    return new Uint32Array(/** @type {WebAssembly.Memory} */ (ex().memory).buffer, b.ptr, n);
  }

  /** @param {Block} b @param {number} n */
  i32(b, n) {
    return new Int32Array(/** @type {WebAssembly.Memory} */ (ex().memory).buffer, b.ptr, n);
  }

  /** @param {ArrayLike<number>} data */
  inF64(data) {
    const b = this.alloc(data.length * 8);
    this.f64(b, data.length).set(data);
    return b;
  }

  /** @param {number} n */
  outF64(n) {
    return this.alloc(n * 8);
  }

  /** @param {ArrayLike<number | bigint>} data @param {string} name */
  inU32(data, name) {
    const b = this.alloc(data.length * 4);
    const v = this.u32(b, data.length);
    for (let i = 0; i < data.length; i += 1) {
      v[i] = index(data[i], name);
    }
    return b;
  }

  /** @param {readonly number[]} data */
  inI32(data) {
    const b = this.alloc(data.length * 4);
    this.i32(b, data.length).set(data);
    return b;
  }

  /** Throws the error of a status that is not 0. @param {number} status */
  check(status) {
    if (status === 0) {
      return;
    }
    const bytes = new Uint8Array(
      /** @type {WebAssembly.Memory} */ (ex().memory).buffer,
      this.detail.ptr,
      DETAIL_BYTES,
    );
    const kind = new Int32Array(bytes.buffer, this.detail.ptr, 1)[0] ?? 5;
    const text = (/** @type {number} */ from, /** @type {number} */ len) => {
      const part = bytes.subarray(from, from + len);
      const end = part.indexOf(0);
      return new TextDecoder().decode(end < 0 ? part : part.subarray(0, end));
    };
    throw new SpectralError(
      KINDS[kind - 1] ?? 'internal',
      camel(text(4, 32)),
      text(36, 64),
    );
  }
}

/**
 * @param {unknown} v
 * @param {string} name
 * @returns {number}
 */
function index(v, name) {
  const n = typeof v === 'bigint' ? Number(v) : v;
  if (typeof n !== 'number' || !Number.isInteger(n) || n < 0 || n > 0xffffffff) {
    throw new SpectralError('invalid-input', name, 'must be an integer from 0 to 4294967295');
  }
  return n;
}

/**
 * @param {readonly string[]} names
 * @param {unknown} v
 * @param {string} name
 * @param {string} fallback
 */
function choice(names, v, name, fallback) {
  const s = v === undefined ? fallback : v;
  const i = names.indexOf(/** @type {string} */ (s));
  if (i < 0) {
    throw new SpectralError('invalid-input', name, `must be one of ${names.join(', ')}`);
  }
  return i;
}

/**
 * @param {unknown} v
 * @param {string} name
 * @param {boolean} complex
 * @returns {ArrayLike<number>}
 */
function samples(v, name, complex) {
  if (v === null || typeof v !== 'object' || typeof (/** @type {any} */ (v).length) !== 'number') {
    throw new SpectralError('invalid-input', name, 'must be an array or a typed array of numbers');
  }
  const a = /** @type {ArrayLike<number>} */ (v);
  if (complex && a.length % 2 !== 0) {
    throw new SpectralError('invalid-input', name, 'must hold pairs (real, imaginary)');
  }
  return a;
}

/**
 * @param {unknown} v
 * @param {boolean} complex
 * @returns {ArrayLike<number>}
 */
function uncertainty(v, complex) {
  if (typeof v === 'number') {
    return complex ? [v, v] : [v];
  }
  return samples(v, 'stdDev', complex);
}

/**
 * @typedef {object} Spec
 * @property {string} name
 * @property {unknown} x
 * @property {boolean} complexIn
 * @property {unknown} stdDev
 * @property {(number | {u32: ArrayLike<number | bigint>, label: string} | {i32: readonly number[]} | {f64: ArrayLike<number>, label: string})[]} mid
 * @property {number} outCount The number of output values (complex numbers when complexOut).
 * @property {boolean} complexOut
 * @property {number} [scratch] The size of the scratch space in complex numbers.
 */

/**
 * Runs one export. Value and uncertainty come back as typed arrays.
 * @param {Spec} s
 * @returns {{value: Float64Array, uncertainty: Float64Array | undefined}}
 */
function run(s) {
  const x = samples(s.x, 'x', s.complexIn);
  const sd = s.stdDev === undefined ? undefined : uncertainty(s.stdDev, s.complexIn);
  return session((a) => {
    /** @type {number[]} */
    const args = [];
    const xb = a.inF64(x);
    args.push(xb.ptr, s.complexIn ? x.length / 2 : x.length);
    if (sd !== undefined) {
      const b = a.inF64(sd);
      args.push(b.ptr, s.complexIn ? sd.length / 2 : sd.length);
    }
    for (const m of s.mid) {
      if (typeof m === 'number') {
        args.push(m);
      } else if ('u32' in m) {
        args.push(a.inU32(m.u32, m.label).ptr, m.u32.length);
      } else if ('f64' in m) {
        args.push(a.inF64(m.f64).ptr, m.f64.length);
      } else {
        args.push(a.inI32(m.i32).ptr, m.i32.length);
      }
    }
    const per = s.complexOut ? 2 : 1;
    const out = a.outF64(s.outCount * per);
    args.push(out.ptr, s.outCount);
    let unc;
    if (sd !== undefined) {
      const per3 = s.complexOut ? 3 : 1;
      unc = a.outF64(s.outCount * per3);
      args.push(unc.ptr, s.outCount);
    }
    if (s.scratch !== undefined) {
      const sc = a.alloc(s.scratch * 16);
      args.push(sc.ptr, s.scratch);
    }
    const fn = `rm_spectralcore_${s.name}${sd === undefined ? '' : '_u'}`;
    a.check(ex()[fn](...args, a.detail.ptr));
    return {
      value: a.f64(out, s.outCount * per).slice(),
      uncertainty: unc === undefined ? undefined : a.f64(unc, s.outCount * (s.complexOut ? 3 : 1)).slice(),
    };
  });
}

/**
 * @param {{value: Float64Array, uncertainty: Float64Array | undefined}} r
 * @param {boolean} complexOut
 */
function pack(r, complexOut) {
  if (r.uncertainty === undefined) {
    return r.value;
  }
  return complexOut
    ? { value: r.value, variance: r.uncertainty }
    : { value: r.value, stdDev: r.uncertainty };
}

/** @param {number} n */
function fftScratch(n) {
  return /** @type {number} */ (ex().rm_spectralcore_fft_scratch_len(n));
}

/** @typedef {{direction?: string, norm?: string, stdDev?: unknown}} Options */

/**
 * @param {string} name
 * @param {boolean} scratch
 */
function complexFunction(name, scratch) {
  /**
   * @param {unknown} x
   * @param {Options} [o]
   */
  return (x, o = {}) => {
    const n = samples(x, 'x', true).length / 2;
    return pack(
      run({
        name,
        x,
        complexIn: true,
        stdDev: o.stdDev,
        mid: [choice(DIRECTIONS, o.direction, 'direction', 'forward'), choice(NORMS, o.norm, 'norm', 'backward')],
        outCount: n,
        complexOut: true,
        ...(scratch ? { scratch: fftScratch(n) } : {}),
      }),
      true,
    );
  };
}

export const dftDirect = complexFunction('dft_direct', false);
export const fft = complexFunction('fft', true);

/**
 * @param {unknown} x
 * @param {{norm?: string, stdDev?: unknown}} [o]
 */
export function rfft(x, o = {}) {
  const n = samples(x, 'x', false).length;
  return pack(
    run({
      name: 'rfft',
      x,
      complexIn: false,
      stdDev: o.stdDev,
      mid: [choice(NORMS, o.norm, 'norm', 'backward')],
      outCount: n === 0 ? 0 : Math.floor(n / 2) + 1,
      complexOut: true,
      scratch: fftScratch(n),
    }),
    true,
  );
}

/**
 * @param {unknown} x
 * @param {{norm?: string, n?: number, stdDev?: unknown}} [o]
 */
export function irfft(x, o = {}) {
  const m = samples(x, 'x', true).length / 2;
  const n = o.n === undefined ? Math.max(0, 2 * (m - 1)) : index(o.n, 'n');
  return pack(
    run({
      name: 'irfft',
      x,
      complexIn: true,
      stdDev: o.stdDev,
      mid: [choice(NORMS, o.norm, 'norm', 'backward')],
      outCount: n,
      complexOut: false,
      scratch: fftScratch(n),
    }),
    false,
  );
}

/**
 * @param {string} name
 * @param {boolean} hasU
 */
function realFunction(name, hasU) {
  /**
   * @param {unknown} x
   * @param {{kind?: string, norm?: string, stdDev?: unknown}} o
   */
  return (x, o) => {
    const n = samples(x, 'x', false).length;
    const kind = choice(REAL_KINDS, o?.kind, 'kind', '');
    if (!hasU && o?.stdDev !== undefined) {
      throw new SpectralError('invalid-input', 'stdDev', 'this function takes no stdDev');
    }
    const scratch = /** @type {number} */ (ex().rm_spectralcore_real_scratch_len(n, kind));
    return pack(
      run({
        name,
        x,
        complexIn: false,
        stdDev: o.stdDev,
        mid: [kind, choice(NORMS, o.norm, 'norm', 'backward')],
        outCount: n,
        complexOut: false,
        scratch,
      }),
      false,
    );
  };
}

export const realTransform = realFunction('real_transform', true);
export const inverseRealTransform = realFunction('inverse_real_transform', false);

/**
 * @param {unknown} shape
 * @param {string} name
 * @returns {ArrayLike<number | bigint>}
 */
function list(shape, name) {
  return /** @type {ArrayLike<number | bigint>} */ (samples(shape, name, false));
}

/**
 * @param {ArrayLike<number | bigint>} shape
 * @param {number} count
 */
function sizeOf(shape, count) {
  let p = 1;
  for (let i = 0; i < shape.length; i += 1) {
    p *= Number(shape[i]);
  }
  return Number.isFinite(p) && p === count ? p : -1;
}

/**
 * Fourier transform along some axes of an N-d array in C order.
 * @param {unknown} x
 * @param {{shape: ArrayLike<number | bigint>, axes: ArrayLike<number | bigint>, direction?: string, norm?: string, stdDev?: unknown}} o
 */
export function fftn(x, o) {
  const n = samples(x, 'x', true).length / 2;
  const shape = list(o?.shape, 'shape');
  const axes = list(o?.axes, 'axes');
  return pack(
    run({
      name: 'fftn',
      x,
      complexIn: true,
      stdDev: o.stdDev,
      mid: [
        { u32: shape, label: 'shape' },
        { u32: axes, label: 'axes' },
        choice(DIRECTIONS, o.direction, 'direction', 'forward'),
        choice(NORMS, o.norm, 'norm', 'backward'),
      ],
      outCount: n,
      complexOut: true,
      scratch: scratchOf('rm_spectralcore_fftn_scratch_len', shape, axes),
    }),
    true,
  );
}

/**
 * Calls a scratch-size export that takes two lists.
 * @param {string} name
 * @param {ArrayLike<number | bigint>} a
 * @param {ArrayLike<number | bigint> | readonly number[]} b
 * @param {boolean} [signed]
 */
function scratchOf(name, a, b, signed = false) {
  return session((s) => {
    const ab = s.inU32(a, 'shape');
    const bb = signed ? s.inI32(/** @type {readonly number[]} */ (b)) : s.inU32(b, 'axes');
    return /** @type {number} */ (ex()[name](ab.ptr, a.length, bb.ptr, b.length));
  });
}

/**
 * A different transform on each axis. `kinds` has one name per axis: none, fft, ifft, dct1 to dct4
 * or dst1 to dst4.
 * @param {unknown} x
 * @param {{shape: ArrayLike<number | bigint>, kinds: readonly string[], norm?: string, stdDev?: unknown}} o
 */
export function transformAxes(x, o) {
  const n = samples(x, 'x', true).length / 2;
  const shape = list(o?.shape, 'shape');
  const names = /** @type {readonly string[]} */ (o.kinds);
  if (!Array.isArray(names)) {
    throw new SpectralError('invalid-input', 'kinds', 'must be an array of names');
  }
  const kinds = names.map((k) => choice(AXIS_KINDS, k, 'kinds', ''));
  return pack(
    run({
      name: 'transform_axes',
      x,
      complexIn: true,
      stdDev: o.stdDev,
      mid: [{ u32: shape, label: 'shape' }, { i32: kinds }, choice(NORMS, o.norm, 'norm', 'backward')],
      outCount: n,
      complexOut: true,
      scratch: scratchOf('rm_spectralcore_transform_axes_scratch_len', shape, kinds, true),
    }),
    true,
  );
}

/**
 * Fourier transform of rows of unequal length. Row i is `x[offsets[i]..offsets[i + 1]]` in complex
 * numbers.
 * @param {unknown} x
 * @param {{offsets: ArrayLike<number | bigint>, direction?: string, norm?: string, stdDev?: unknown}} o
 */
export function fftBatch(x, o) {
  const n = samples(x, 'x', true).length / 2;
  const offsets = list(o?.offsets, 'offsets');
  const scratch = session((s) => {
    const b = s.inU32(offsets, 'offsets');
    return /** @type {number} */ (ex().rm_spectralcore_fft_batch_scratch_len(b.ptr, offsets.length));
  });
  return pack(
    run({
      name: 'fft_batch',
      x,
      complexIn: true,
      stdDev: o.stdDev,
      mid: [
        { u32: offsets, label: 'offsets' },
        choice(DIRECTIONS, o.direction, 'direction', 'forward'),
        choice(NORMS, o.norm, 'norm', 'backward'),
      ],
      outCount: n,
      complexOut: true,
      scratch,
    }),
    true,
  );
}

/**
 * @param {string} name
 * @param {number} count
 * @param {number[]} lead
 */
function freq(name, count, lead, spacing = 1) {
  return session((a) => {
    const out = a.outF64(count);
    a.check(ex()[name](...lead, spacing, out.ptr, count, a.detail.ptr));
    return a.f64(out, count).slice();
  });
}

/** @param {unknown} n @param {number} [spacing] */
export function fftfreq(n, spacing = 1) {
  return freq('rm_spectralcore_fftfreq', index(n, 'n'), [], spacing);
}

/** @param {unknown} n @param {number} [spacing] */
export function rfftfreq(n, spacing = 1) {
  const m = index(n, 'n');
  return freq('rm_spectralcore_rfftfreq', Math.floor(m / 2) + 1, [m], spacing);
}

/** @param {string} name */
function shiftFunction(name) {
  /**
   * @param {unknown} x
   * @param {{shape: ArrayLike<number | bigint>, axes: ArrayLike<number | bigint>}} o
   */
  return (x, o) => {
    const data = samples(x, 'x', true);
    const shape = list(o?.shape, 'shape');
    const axes = list(o?.axes, 'axes');
    return session((a) => {
      const b = a.inF64(data);
      const sh = a.inU32(shape, 'shape');
      const ax = a.inU32(axes, 'axes');
      a.check(ex()[name](b.ptr, data.length / 2, sh.ptr, shape.length, ax.ptr, axes.length, a.detail.ptr));
      return a.f64(b, data.length).slice();
    });
  };
}

export const fftshift = shiftFunction('rm_spectralcore_fftshift');
export const ifftshift = shiftFunction('rm_spectralcore_ifftshift');

/** @param {unknown} n */
export function nextFastLen(n) {
  const m = index(n, 'n');
  return session((a) => {
    const out = a.alloc(4);
    a.check(ex().rm_spectralcore_next_fast_len(m, out.ptr, a.detail.ptr));
    return a.u32(out, 1)[0] ?? 0;
  });
}

/**
 * Amplitude and phase with their standard uncertainties, from the value `[re, im]` and its
 * variance `[var re, var im, covariance]`. A value that is zero within its uncertainty throws.
 * @param {ArrayLike<number>} value
 * @param {ArrayLike<number>} variance
 */
export function polar(value, variance) {
  if (value?.length !== 2) {
    throw new SpectralError('invalid-input', 'value', 'must hold 2 numbers');
  }
  if (variance?.length !== 3) {
    throw new SpectralError('invalid-input', 'variance', 'must hold 3 numbers');
  }
  return session((a) => {
    const out = a.alloc(32);
    a.check(
      ex().rmw_polar(value[0], value[1], variance[0], variance[1], variance[2], out.ptr, a.detail.ptr),
    );
    const v = a.f64(out, 4);
    return {
      amplitude: v[0] ?? NaN,
      amplitudeStdDev: v[1] ?? NaN,
      phase: v[2] ?? NaN,
      phaseStdDev: v[3] ?? NaN,
    };
  });
}

/** The size of the module memory in bytes. It does not grow from call to call. */
export function memoryBytes() {
  return /** @type {WebAssembly.Memory} */ (ex().memory).buffer.byteLength;
}

/**
 * Fourier transform of real samples of an N-d array in C order, along some axes. The last of
 * `axes` keeps n / 2 + 1 bins.
 * @param {unknown} x
 * @param {{shape: ArrayLike<number | bigint>, axes: ArrayLike<number | bigint>, norm?: string, stdDev?: unknown}} o
 */
export function rfftn(x, o) {
  samples(x, 'x', false);
  const shape = list(o?.shape, 'shape');
  const axes = list(o?.axes, 'axes');
  const dims = Array.from(shape, Number);
  const last = axes.length > 0 ? Number(axes[axes.length - 1]) : -1;
  if (last >= 0 && last < dims.length) {
    dims[last] = Math.floor((dims[last] ?? 0) / 2) + 1;
  }
  return pack(
    run({
      name: 'rfftn',
      x,
      complexIn: false,
      stdDev: o.stdDev,
      mid: [
        { u32: shape, label: 'shape' },
        { u32: axes, label: 'axes' },
        choice(NORMS, o.norm, 'norm', 'backward'),
      ],
      outCount: dims.reduce((p, d) => p * d, 1),
      complexOut: true,
      scratch: scratchOf('rm_spectralcore_rfftn_scratch_len', shape, axes),
    }),
    true,
  );
}

/**
 * Inverse of `rfftn`. `shape` is the shape of the real result.
 * @param {unknown} x
 * @param {{shape: ArrayLike<number | bigint>, axes: ArrayLike<number | bigint>, norm?: string, stdDev?: unknown}} o
 */
export function irfftn(x, o) {
  samples(x, 'x', true);
  const shape = list(o?.shape, 'shape');
  const axes = list(o?.axes, 'axes');
  return pack(
    run({
      name: 'irfftn',
      x,
      complexIn: true,
      stdDev: o.stdDev,
      mid: [
        { u32: shape, label: 'shape' },
        { u32: axes, label: 'axes' },
        choice(NORMS, o.norm, 'norm', 'backward'),
      ],
      outCount: Array.from(shape, Number).reduce((p, d) => p * d, 1),
      complexOut: false,
      scratch: scratchOf('rm_spectralcore_irfftn_scratch_len', shape, axes),
    }),
    false,
  );
}

/**
 * @param {string} name
 * @param {boolean} hasU
 */
function hartleyFunction(name, hasU) {
  /**
   * @param {unknown} x
   * @param {{norm?: string, stdDev?: unknown}} [o]
   */
  return (x, o = {}) => {
    if (!hasU && o.stdDev !== undefined) {
      throw new SpectralError('invalid-input', 'stdDev', 'this function takes no stdDev');
    }
    const n = samples(x, 'x', false).length;
    return pack(
      run({
        name,
        x,
        complexIn: false,
        stdDev: o.stdDev,
        mid: [choice(NORMS, o.norm, 'norm', 'backward')],
        outCount: n,
        complexOut: false,
      }),
      false,
    );
  };
}

export const hartley = hartleyFunction('hartley', true);
export const inverseHartley = hartleyFunction('inverse_hartley', false);

/**
 * @param {string} name
 * @param {boolean} inverse
 */
function mdctFunction(name, inverse) {
  /**
   * @param {unknown} x
   * @param {{window: ArrayLike<number>}} o
   */
  return (x, o) => {
    const n = samples(x, 'x', false).length;
    const window = samples(o?.window, 'window', false);
    return /** @type {Float64Array} */ (
      pack(
        run({
          name,
          x,
          complexIn: false,
          stdDev: undefined,
          mid: [{ f64: window, label: 'window' }],
          outCount: inverse ? 2 * n : Math.floor(n / 2),
          complexOut: false,
        }),
        false,
      )
    );
  };
}

export const mdct = mdctFunction('mdct', false);
export const imdct = mdctFunction('imdct', true);

/**
 * @param {string} name
 */
function walshFunction(name) {
  /**
   * @param {unknown} x
   * @param {{order?: string, norm?: string}} [o]
   */
  return (x, o = {}) => {
    const n = samples(x, 'x', false).length;
    return /** @type {Float64Array} */ (
      pack(
        run({
          name,
          x,
          complexIn: false,
          stdDev: undefined,
          mid: [choice(WALSH_ORDERS, o.order, 'order', 'natural'), choice(NORMS, o.norm, 'norm', 'backward')],
          outCount: n,
          complexOut: false,
        }),
        false,
      )
    );
  };
}

export const walshHadamard = walshFunction('walsh_hadamard');
export const inverseWalshHadamard = walshFunction('inverse_walsh_hadamard');

export * from './number-forms.js';
