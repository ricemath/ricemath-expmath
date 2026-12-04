import { ExpmathError, STATUS } from "../../wasm/js/expmath.js";
import type { Expmath } from "../../wasm/js/expmath.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
export type Cell = number | boolean | string;
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let active: Expmath | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code}: ${message}`);

export function setEngine(value: Expmath): void {
  active = value;
}
export function engine(): Expmath {
  if (!active) throw new Error("Excel engine has not been initialized");
  return active;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof ExpmathError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}
export function integer(value: number, name: string, min: number, max: number): number {
  if (!Number.isInteger(value) || value < min || value > max) {
    throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", name, "integer outside range");
  }
  return value;
}
export function integers(range: number[][], name: string): bigint[] {
  return range.flat().map((value: number): bigint => {
    integer(value, name, -(2 ** 63), 2 ** 63);
    const exact = BigInt(value);
    if (exact < -(1n << 63n) || exact >= 1n << 63n) {
      throw new ExpmathError(STATUS.INVALID_INPUT, "invalid_input", name, "outside i64");
    }
    return exact;
  });
}
export function cell(value: bigint): Cell {
  return value > BigInt(Number.MAX_SAFE_INTEGER) || value < BigInt(Number.MIN_SAFE_INTEGER)
    ? String(value)
    : Number(value);
}
