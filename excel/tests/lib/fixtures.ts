import { readFileSync } from "node:fs";

/** One row of `tests/fixtures/values.tsv`. */
export interface FixtureRow {
  readonly function: string;
  readonly args: readonly string[];
  /** Empty, or the kind of the error. */
  readonly error: string;
  /** The expected value as text. */
  readonly value: string;
  /** The size for an error limit, or empty. */
  readonly scale: string;
}

/** Reads the fixture file: `#` lines and the header line are skipped, fields are tab separated. */
export function readFixtures(path: string): FixtureRow[] {
  const rows: FixtureRow[] = [];
  for (const line of readFileSync(path, "utf8").split("\n")) {
    if (line === "" || line.startsWith("#")) {
      continue;
    }
    const c = line.split("\t");
    if (c[0] === "function") {
      continue;
    }
    rows.push({
      function: c[0] ?? "",
      args: (c[1] ?? "").split(";"),
      error: c[2] ?? "",
      value: c[3] ?? "",
      scale: c[4] ?? "",
    });
  }
  return rows;
}

/** The numbers of a list with commas. A `-` field or an empty field gives no number. */
export function list(text: string): number[] {
  return text
    .split(",")
    .filter((t) => t !== "" && t !== "-")
    .map(Number);
}

/** The bits of doubles, read through a `DataView`. */
export function bitsOf(values: readonly number[]): bigint[] {
  const view = new DataView(new ArrayBuffer(8));
  return values.map((v) => {
    view.setFloat64(0, v);
    return view.getBigUint64(0);
  });
}
