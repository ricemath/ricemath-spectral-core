import type * as Wrapper from "../../wasm/js/index.js";

/** The double-precision functions of the wasm wrapper: the loaded module. */
export interface Engine {
  readonly f64: typeof Wrapper;
}

/** The Excel error codes that the add-in gives. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

/** Makes the error object that Excel shows. Part 3 passes `CustomFunctions.Error`. */
export type ErrorFactory = (code: ExcelErrorCode, detail: string) => Error;

const defaultFactory: ErrorFactory = (code, detail) => new Error(`${code}: ${detail}`);

let current: Engine | undefined;
let factory: ErrorFactory = defaultFactory;

/** Sets the loaded engine. */
export function setEngine(e: Engine): void {
  current = e;
}

/** Gives the loaded engine. It throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) {
    throw new Error("engine is not loaded: call setEngine first");
  }
  return current;
}

/** Sets the error factory. */
export function setErrorFactory(f: ErrorFactory): void {
  factory = f;
}

/** Makes an Excel error with the current factory. */
export function excelError(code: ExcelErrorCode, detail: string): Error {
  return factory(code, detail);
}

/** Throws `#NUM!` for an input that is not valid. The text names the input. */
export function invalidInput(name: string, reason: string): never {
  throw excelError("#NUM!", `${name} ${reason}`);
}

interface SpectralLike {
  readonly kind: string;
  readonly argument: string;
  readonly reason: string;
}

function isSpectralError(e: unknown): e is Error & SpectralLike {
  return e instanceof Error && e.name === "SpectralError" && "kind" in e && "argument" in e;
}

/**
 * Runs a call of the wrapper. Invalid input and no value become `#NUM!` with the input name;
 * other wrapper errors become `#VALUE!`. Other exceptions pass.
 */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (e: unknown) {
    if (!isSpectralError(e)) {
      throw e;
    }
    const name = e.argument === "" ? "input" : e.argument;
    const detail = `${name}: ${e.reason}`;
    if (e.kind === "invalid-input" || e.kind === "no-value") {
      throw excelError("#NUM!", detail);
    }
    throw excelError("#VALUE!", detail);
  }
}
