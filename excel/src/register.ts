import { load } from "../../wasm/js/expmath.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  CF_TERMS: functions.cf_terms,
  CONVERGENTS: functions.convergents,
  CF_VALUE: functions.cf_value,
  LLL_REDUCE: functions.lll_reduce,
  HERMITE_NORMAL_FORM: functions.hermite_normal_form,
  SMITH_NORMAL_FORM: functions.smith_normal_form,
  INTEGER_KERNEL: functions.integer_kernel,
  SOLVE_INTEGER: functions.solve_integer,
  PADE: functions.pade,
  PADE_EVAL: functions.pade_eval,
  SERIES_RECIPROCAL: functions.series_reciprocal,
  SERIES_EXP: functions.series_exp,
  SERIES_LOG: functions.series_log,
  PSLQ: functions.pslq,
  FIND_POLY: functions.find_poly,
  IDENTIFY_LINEAR: functions.identify_linear,
  SQRT_CF: functions.sqrt_cf,
  PELL: functions.pell,
  PELL_NEGATIVE: functions.pell_negative,
  QUADRATIC_CF: functions.quadratic_cf,
  PELL_NTH: functions.pell_nth,
  PELL_GENERAL: functions.pell_general,
  PELL_GENERAL_NEXT: functions.pell_general_next,
  FAREY_NEIGHBORS: functions.farey_neighbors,
  SIMPLEST_BETWEEN: functions.simplest_between,
  BEST_RATIONAL: functions.best_rational,
  RATIONAL_WITHIN: functions.rational_within,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_expmath_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
