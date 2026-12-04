import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const view = new DataView(new ArrayBuffer(8));
export function decode(hex: string, kind = "n"): number | string {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return kind === "n"
    ? view.getFloat64(0)
    : String(kind === "u" ? view.getBigUint64(0) : view.getBigInt64(0));
}
export function bits(value: number | boolean | string, kind: string): string {
  if (kind === "n") view.setFloat64(0, Number(value));
  else view.setBigUint64(0, BigInt.asUintN(64, BigInt(value)));
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export const split = (field: string): string[] => (field === "-" ? [] : field.split(","));
export async function fixtures(): Promise<Map<string, string[]>> {
  const rows = new Map<string, string[]>();
  for (const file of [
    "fixtures/cases.tsv",
    "fixtures/cases_f32.tsv",
    "data/farey.tsv",
    "data/kernel.tsv",
    "data/normal_forms.tsv",
    "data/pell_general.tsv",
    "data/quadratic_cf.tsv",
    "data/series.tsv",
    "data/series_f32.tsv",
  ]) {
    const text = await readFile(new URL(`../../../tests/${file}`, import.meta.url), "utf8");
    text
      .trimEnd()
      .split("\n")
      .forEach((line: string, i: number): void => {
        if (line && !line.startsWith("#") && !line.startsWith("function\t"))
          rows.set(`${file}:${String(i + 1)}`, line.split("\t"));
      });
  }
  return rows;
}
type Record = [string, string, string, string, string, string, string];
export async function results(): Promise<Record[]> {
  const path = process.env.RICEMATH_EXPMATH_RESULTS;
  assert.ok(path, "RICEMATH_EXPMATH_RESULTS must name the native results file");
  const lines = (await readFile(path, "utf8"))
    .trimEnd()
    .split("\n")
    .map((line: string): string[] => line.split("\t"));
  const end = lines.pop()?.[0];
  assert.equal(end, `END ${String(lines.filter((r: string[]): boolean => r[0] === "R").length)}`);
  assert.ok(lines.every((r: string[]): boolean => r[0] === "R" || r[0] === "S"));
  return lines as Record[];
}
