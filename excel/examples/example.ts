import { readFileSync } from "node:fs";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import { FFTFREQ, FFTN, NEXT_FAST_LEN, POLAR, RFFT } from "../src/functions.ts";

function show(value: number): string {
  return value.toPrecision(12);
}

function line(formula: string, run: () => number[][]): string {
  try {
    const rows = run().map((row) => row.map(show).join("  "));
    return `${formula}\n  ${rows.join("\n  ")}`;
  } catch (e: unknown) {
    const message = e instanceof Error ? e.message : String(e);
    return `${formula}\n  ${message}`;
  }
}

/** Runs the example with the wasm module at `path` and gives the table as text. */
export async function table(path: string): Promise<string> {
  await wrapper.init(readFileSync(path));
  setEngine({ f64: wrapper });
  const lines = [
    line("=SPECTRALCORE.NEXT_FAST_LEN(1001)", () => [[NEXT_FAST_LEN(1001)]]),
    line("=SPECTRALCORE.POLAR(A1:B1, C1:E1)", () => POLAR([[3, 4]], [[0.01, 0.02, 0.003]])),
    line("=SPECTRALCORE.FFTFREQ(5, 0.1)", () => FFTFREQ(5, 0.1)),
    line("=SPECTRALCORE.RFFT(A1:A4, 0)", () => RFFT([[1], [2], [3], [4]], 0)),
    line("=SPECTRALCORE.NEXT_FAST_LEN(0)", () => [[NEXT_FAST_LEN(0)]]),
    line("=SPECTRALCORE.FFTN(A1:B3, C1:C2, D1:D2, 0, 0)", () =>
      FFTN(
        [
          [1, 0],
          [2, 0],
          [3, 0],
        ],
        [[2], [2]],
        [[0], [1]],
        0,
        0,
      ),
    ),
  ];
  return lines.join("\n");
}

if (process.argv[1] === import.meta.filename) {
  const path = process.argv[2];
  if (path === undefined) {
    throw new Error("usage: node example.ts <wasm file>");
  }
  console.log(await table(path));
}
