import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/expmath.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { best_rational, cf_value, pade_eval, pell, series_exp } from "../src/functions.ts";
import type { Cell } from "../src/engine.ts";

const path = process.argv[2];
if (!path) throw new Error("Pass the WebAssembly module path as the first argument");
setEngine(await load(await readFile(path)));

function show(formula: string, fn: () => number | Cell[][]): void {
  try {
    const result = fn();
    const rows = typeof result === "number" ? [[result]] : result;
    const text = rows
      .map((row: Cell[]): string =>
        row
          .map((value: Cell): string =>
            typeof value === "number" ? value.toPrecision(12) : String(value),
          )
          .join(", "),
      )
      .join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Result (spill columns separated by commas; rows by semicolons)");
show("=EXPMATH.CF_VALUE({1,2,2})", (): number => cf_value([[1, 2, 2]]));
show("=EXPMATH.BEST_RATIONAL(0.5,10)", (): Cell[][] => best_rational(0.5, 10));
show("=EXPMATH.PELL(2)", (): Cell[][] => pell(2));
show("=EXPMATH.PADE_EVAL({1,0.5},{1,-0.5},0.5)", (): number =>
  pade_eval([[1, 0.5]], [[1, -0.5]], 0.5),
);
show("=EXPMATH.SERIES_EXP({0,1,0},3)", (): Cell[][] => series_exp([[0, 1, 0]], 3));
show("=EXPMATH.PELL(4)", (): Cell[][] => pell(4));
// Demonstrate the transport error mapping without corrupting an instance or allocating a huge range.
show("transport diagnostic (not a worksheet formula)", (): number =>
  call((): number => Number(engine().f64.call("unknown_function", []))),
);
