import * as adapters from "../src/functions.ts";
import type { Cell } from "../src/engine.ts";

type Adapter = (...args: unknown[]) => number | Cell[][];
const table = adapters as unknown as Record<string, Adapter>;

// Turn the argument text of a formula into values: {1,2;3,4} is a range, a number is a number.
function parseArguments(text: string): unknown[] {
  const json = text.replace(/\{([^}]*)\}/gu, (_whole: string, body: string): string => {
    const rows = body.split(";").map((row: string): string => `[${row}]`);
    return `[${rows.join(",")}]`;
  });
  return JSON.parse(`[${json}]`) as unknown[];
}

function show(value: Cell): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : String(value);
}

// Run one formula such as `=EXPMATH.PELL(61)` through the adapters of the add-in.
// The result is `formula | result`, with spill columns separated by commas and rows by semicolons.
export function evaluate(formula: string): string {
  const match = /^=EXPMATH\.([A-Z0-9_]+)\((.*)\)$/u.exec(formula);
  if (!match?.[1]) throw new Error(`not an EXPMATH formula: ${formula}`);
  const adapter = table[match[1].toLowerCase()];
  if (!adapter) throw new Error(`unknown function: ${match[1]}`);
  try {
    const result = adapter(...parseArguments(match[2] ?? ""));
    const rows = typeof result === "number" ? [[result]] : result;
    const text = rows.map((row: Cell[]): string => row.map(show).join(", ")).join("; ");
    return `${formula} | ${text}`;
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return `${formula} | ${error.message}`;
  }
}
