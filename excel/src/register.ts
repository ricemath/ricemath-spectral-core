import * as wrapper from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as fn from "./functions.ts";

// The few parts of the Office.js API that this file uses. No typings package is needed.
declare const Office: { onReady(callback: () => void): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, implementation: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
};
declare const ErrorCode: {
  invalidNumber: string;
  notAvailable: string;
  invalidValue: string;
};

const WASM_FILE = "ricemath_spectral_core_wasm.wasm";

/** Every custom function id, with its implementation. One map: the test compares it to functions.json. */
export const ASSOCIATIONS: Readonly<Record<string, (...args: never[]) => unknown>> = {
  POLAR: fn.POLAR,
  DFT_DIRECT: fn.DFT_DIRECT,
  DFT_DIRECT_U: fn.DFT_DIRECT_U,
  NEXT_FAST_LEN: fn.NEXT_FAST_LEN,
  FFT: fn.FFT,
  FFT_U: fn.FFT_U,
  RFFT: fn.RFFT,
  RFFT_U: fn.RFFT_U,
  IRFFT: fn.IRFFT,
  IRFFT_U: fn.IRFFT_U,
  FFTN: fn.FFTN,
  FFTN_U: fn.FFTN_U,
  FFTFREQ: fn.FFTFREQ,
  RFFTFREQ: fn.RFFTFREQ,
  FFTSHIFT: fn.FFTSHIFT,
  IFFTSHIFT: fn.IFFTSHIFT,
  REAL_TRANSFORM: fn.REAL_TRANSFORM,
  INVERSE_REAL_TRANSFORM: fn.INVERSE_REAL_TRANSFORM,
  REAL_TRANSFORM_U: fn.REAL_TRANSFORM_U,
  TRANSFORM_AXES: fn.TRANSFORM_AXES,
  TRANSFORM_AXES_U: fn.TRANSFORM_AXES_U,
  FFT_BATCH: fn.FFT_BATCH,
  FFT_BATCH_U: fn.FFT_BATCH_U,
  RFFTN: fn.RFFTN,
  RFFTN_U: fn.RFFTN_U,
  IRFFTN: fn.IRFFTN,
  IRFFTN_U: fn.IRFFTN_U,
  HARTLEY: fn.HARTLEY,
  INVERSE_HARTLEY: fn.INVERSE_HARTLEY,
  HARTLEY_U: fn.HARTLEY_U,
  MDCT: fn.MDCT,
  IMDCT: fn.IMDCT,
  WALSH_HADAMARD: fn.WALSH_HADAMARD,
  INVERSE_WALSH_HADAMARD: fn.INVERSE_WALSH_HADAMARD,
};

/** Fetches the module next to the page and starts the wrapper. */
async function load(): Promise<void> {
  const response = await fetch(WASM_FILE);
  await wrapper.init(await response.arrayBuffer());
  setEngine({ f64: wrapper });
}

function codeOf(code: ExcelErrorCode): string {
  if (code === "#NUM!") return ErrorCode.invalidNumber;
  if (code === "#N/A") return ErrorCode.notAvailable;
  return ErrorCode.invalidValue;
}

/** Loads the module, sets the engine and the error factory, and associates every function. */
export async function register(): Promise<void> {
  await load();
  setErrorFactory((code, detail) => new CustomFunctions.Error(codeOf(code), detail));
  for (const [id, implementation] of Object.entries(ASSOCIATIONS)) {
    CustomFunctions.associate(id, implementation);
  }
}

// Outside Excel (under Node) there is no `Office`: the module only exports.
if (typeof Office !== "undefined") {
  void Office.onReady(() => {
    void register();
  });
}
