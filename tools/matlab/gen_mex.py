"""Generate the MEX gateway table and the ricemath.expmath wrappers from the C header."""

import argparse
import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_expmath.h"
OUT = ROOT / "matlab/generated"
WRAP = OUT / "+ricemath/+expmath"
COPYRIGHT = (ROOT / "LICENSE-MIT").read_text().splitlines()[2]
DECL = re.compile(r"^int32_t rm_expmath_(\w+)\((.*)\);$")
HELPERS = {"error_kind", "error_kind_name", "version"}
# C type: (gateway kind, MATLAB class)
KINDS = {
    "double": ("RMX_F", "double"),
    "float": ("RMX_F", "single"),
    "int32_t": ("RMX_I32", "int32"),
    "int64_t": ("RMX_I64", "int64"),
    "uint32_t": ("RMX_U32", "uint32"),
    "uint64_t": ("RMX_U64", "uint64"),
    "size_t": ("RMX_U64", "uint64"),
}


def parse(text: str) -> dict:
    """Return {name: {"doc", "f64", "f32"}} from the header.

    Params are (type, name, stars, const).
    """
    funcs: dict = {}
    doc = ""
    for line in text.splitlines():
        m = re.match(r"^/\* (.*) \*/$", line)
        if m:
            doc = m.group(1)
        d = DECL.match(line)
        if not d:
            continue
        name, args = d.groups()
        # The forms of this language come with its own task (docs/language-coverage.md).
        if name.endswith(("_ratio", "_i64")) or name == "constant_dd_f32":
            continue
        params = []
        for a in args.split(", "):
            t, _, n = a.rpartition(" ")
            base = t.replace("const ", "").strip()
            params.append((base, n.lstrip("*"), n.count("*"), "const" in t))
        entry = funcs.setdefault(name.removesuffix("_f32"), {"doc": doc, "f64": None, "f32": None})
        entry["f32" if name.endswith("_f32") else "f64"] = params[:-1]
        if not name.endswith("_f32"):
            entry["doc"] = doc
    return funcs


def split(params: list) -> tuple | None:
    """Return (inputs, outputs), or None when a slice, buffer or callback is needed."""
    if any(p[3] or p[0] == "size_t" or (p[2] and p[1].endswith("_len")) for p in params):
        return None
    ins = [(t, n) for t, n, s, _ in params if not s]
    outs = [(t, n) for t, n, s, _ in params if s]
    if any(t not in KINDS for t, _ in ins + outs):
        return None
    return ins, outs


# Output lengths not inferable from inputs are explicit wrapper arguments.
LENGTHS = {"cf_terms": ["terms_len"], "pade": ["num_len", "den_len"],
           "find_poly": ["coeffs_len"], "series_reciprocal": ["out_len"],
           "series_exp": ["out_len"], "series_log": ["out_len"]}
INOUT = {"lll_reduce": "basis", "hermite_normal_form": "a", "smith_normal_form": "a"}
GROW = {
    "sqrt_cf": ("terms", "out_period"),
    "quadratic_cf": ("terms", "out_k + out_period"),
    "pell_general": ("out", "out_count"),
}


def slices(name: str, params: list) -> tuple:
    """Return public inputs and outputs for a buffer function."""
    buffers = {n for _, n, s, _ in params if s and any(q[1] == n + "_len" for q in params)}
    ins = [(t, n) for t, n, s, c in params if c or n == INOUT.get(name)
           or (not s and (t != "size_t" or n in ("cols", "dim")))]
    ins += [("size_t", n) for n in LENGTHS.get(name, [])]
    outs = [(t, n) for t, n, s, c in params if s and not c and n != "work"]
    return ins, outs, buffers


def slice_sizes(name: str, params: list) -> dict:
    """Infer output and workspace lengths from the C buffer contracts."""
    ins, _outs, buffers = slices(name, params)
    names = {n: i for i, (_, n) in enumerate(ins)}
    sizes = {n + "_len": f"mxGetNumberOfElements(args[{names[n]}])"
             for n in buffers if n in names}
    sizes.update({
        "p_len": "terms_len", "q_len": "terms_len", "rel_len": "x_len",
        "coeffs_len": "basis_len + 1", "work_len": "den_len ? (den_len - 1) * den_len : 0",
        "diag_len": "cols ? (a_len / cols < cols ? a_len / cols : cols) : 0",
        "kernel_len": "cols * cols",
    })
    sizes.update({n: f"rmx_length(args[{names[n]}])" for n in LENGTHS.get(name, [])})
    if name == "solve_integer":
        sizes["x_len"] = "cols"
    if name in GROW:
        sizes[GROW[name][0] + "_len"] = "0"
    return sizes


def slice_storage(name: str, params: list) -> list:
    """Declare scalars, buffer lengths and scalar outputs in C parameter order."""
    ins, _, buffers = slices(name, params)
    names = {n: i for i, (_, n) in enumerate(ins)}
    sizes = slice_sizes(name, params)
    lines = [
        f"    {t} {n} = *({t} *)rmx_data(args[{names[n]}], {KINDS[t][0]}, single, 1);"
        for t, n, stars, _ in params
        if (not stars and t != "size_t") or n in ("cols", "dim")
    ]
    # Declare lengths in pointer order so derived sizes refer to preceding lengths.
    for t, n, stars, _ in params:
        if t == "size_t" and not stars and n not in ("cols", "dim"):
            if n.removesuffix("_len") in names:
                index = names[n.removesuffix("_len")]
                value = f'rmx_input_extent(lengths, "{n}", args[{index}])'
            else:
                value = f'rmx_extent(lengths, "{n}", {sizes[n]})'
            lines.append(f"    size_t {n} = {value};")
    for t, n, stars, _ in params:
        if stars and n not in buffers:
            lines.append(f"    {t} {n} = 0;")
    return lines


def slice_buffers(name: str, params: list) -> list:
    """Allocate distinct typed buffers, copying inputs that are mutated in place."""
    ins, _, buffers = slices(name, params)
    names = {n: i for i, (_, n) in enumerate(ins)}
    lines = []
    for t, n, _stars, _ in params:
        if n in buffers:
            length = f"2 * {n}_len" if name == "pell_general" else f"{n}_len"
            if n in names:
                lines.append(
                    f"    mxArray *v_{n} = rmx_vector(args[{names[n]}], {KINDS[t][0]}, single);"
                )
            else:
                lines.append(f"    mxArray *v_{n} = rmx_buffer({length}, {KINDS[t][0]}, single);")
    return lines


def slice_result(name: str, params: list) -> list:
    """Pack scalar outputs and column vectors into the public result."""
    _, outs, buffers = slices(name, params)
    lines = []
    if name == "cf_terms":
        lines.append("    mxSetM(v_terms, (mwSize)out_n);")
    if name == "integer_kernel":
        lines.append("    mxSetM(v_kernel, (mwSize)(out * cols));")
    for t, n in outs:
        if n not in buffers:
            ct = "uint64_t" if t == "size_t" else t
            lines += [
                f"    mxArray *v_{n} = rmx_buffer(1, {KINDS[t][0]}, single);",
                f"    *({ct} *)mxGetData(v_{n}) = {n};",
            ]
    if len(outs) == 1:
        return [*lines, f"    return v_{outs[0][1]};"]
    fields = ", ".join(f'"{n}"' for _, n in outs)
    lines += [
        f"    const char *fields[] = {{{fields}}};",
        f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(outs)}, fields);",
    ]
    lines += [f"    mxSetFieldByNumber(result, 0, {i}, v_{n});" for i, (_, n) in enumerate(outs)]
    return [*lines, "    return result;"]


def slice_call(name: str, params: list, suffix: str) -> list:
    """Generate a C call, probing and growing counted buffers once."""
    _, outs, buffers = slices(name, params)
    grow = GROW.get(name)
    lines = slice_storage(name, params)
    if grow:
        lines.append("    for (int pass = 0; pass < 2; pass++) {")
    lines += slice_buffers(name, params)
    args = [
        f"({t} *)mxGetData(v_{n})" if n in buffers else "&" + n if stars else n
        for t, n, stars, _ in params
    ]
    lines += [
        "    rm_expmath_error_detail detail;",
        f"    int32_t status = rm_expmath_{name}{suffix}({', '.join([*args, '&detail'])});",
    ]
    for _t, n, _stars, _ in params:
        if n in buffers and n not in {q[1] for q in outs}:
            lines.append(f"    mxDestroyArray(v_{n});")
    lines += [
        "    if (status != 0) {", "        *error = failure(status, &detail);",
        "        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }",
    ]
    if grow:
        n, count = grow
        lines += [
            (f'    if (pass == 0 && (lengths == NULL || '
             f'mxGetField(lengths, 0, "{grow[0]}_len") == NULL)) {{'),
            f"        mxDestroyArray(v_{n});",
            f"        {n}_len = {count};",
            "        continue;",
            "    }",
        ]
    lines += slice_result(name, params)
    if grow:
        lines += ["    }", "    return NULL;"]
    return lines


def slice_table(funcs: dict) -> list:
    """Generate the buffer entry points and dispatcher."""
    lines = []
    for name, f in funcs.items():
        if name in HELPERS or split(f["f64"]):
            continue
        for key, suffix in (("f64", ""), ("f32", "_f32")):
            if f[key]:
                lines += [
                    f"static mxArray *slice_{name}{suffix}(int single, const mxArray *const *args,",
                    "                                    mxArray **error, const mxArray *lengths)",
                    "{",
                    "    (void)single;",
                    *slice_call(name, f[key], suffix),
                    "}",
                    "",
                ]
    names = ", ".join(f'"{n}"' for n in funcs if n not in HELPERS)
    lines += [
        f"static const char *const RMX_NAMES[] = {{{names}}};",
        "#define RMX_ALL_COUNT (sizeof RMX_NAMES / sizeof RMX_NAMES[0])",
    ]
    lines += [
        "static mxArray *run_slice(const char *name, int single, int nin,",
        "                          const mxArray *const *args, mxArray **error)",
        "{",
    ]
    for name, f in funcs.items():
        if name in HELPERS or split(f["f64"]):
            continue
        ins, _, _ = slices(name, f["f64"])
        lines += [
            f'    if (strcmp(name, "{name}") == 0) {{',
            f"        if (nin != {len(ins)} && nin != {len(ins) + 1}) {{",
            '            mexErrMsgIdAndTxt(RMX_INVALID, "%s", "wrong number of inputs");',
            "        }",
            f"        const mxArray *lengths = nin == {len(ins) + 1} ? args[nin - 1] : NULL;",
        ]
        if f["f32"]:
            lines += [f"        if (single) {{ return slice_{name}_f32(1, args, error, lengths); }}"
                      ]
        lines += [f"        return slice_{name}(0, args, error, lengths);", "    }"]
    return [*lines, "    return NULL;", "}", ""]


def variant(name: str, params: list, suffix: str) -> str:
    """Return the C call of one export."""
    ins, outs = split(params)
    args = [f"*({t} const *)in[{i}]" for i, (t, _) in enumerate(ins)]
    args += [f"({t} *)out[{i}]" for i, (t, _) in enumerate(outs)]
    return f"rm_expmath_{name}{suffix}({', '.join([*args, 'd'])})"


def bound(funcs: dict) -> dict:
    """Return the functions the gateway binds, in header order."""
    return {
        n: f
        for n, f in funcs.items()
        if n not in HELPERS and f["f64"] is not None and split(f["f64"])
    }


def table(funcs: dict) -> str:
    """Return the text of the gateway table header."""
    lines = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_EXPMATH_MEX_TABLE_H",
        "#define RICEMATH_EXPMATH_MEX_TABLE_H",
        "",
    ]
    rows = []
    for name, f in bound(funcs).items():
        ins, outs = split(f["f64"])
        lines += [
            f"static int32_t call_{name}(int single, const void *const *in, void *const *out,",
            "                         rm_expmath_error_detail *d)",
            "{",
            "    (void)single;",
            "    (void)in;",
            "    (void)out;",
        ]
        if f["f32"]:
            ret = f"        return {variant(name, f['f32'], '_f32')};"
            lines += ["    if (single) {", ret, "    }"]
        lines += [f"    return {variant(name, f['f64'], '')};", "}", ""]
        ik = ", ".join(KINDS[t][0] for t, _ in ins)
        ok = ", ".join(KINDS[t][0] for t, _ in outs)
        on = ", ".join(f'"{n}"' for _, n in outs)
        rows.append(
            f'    {{"{name}", {len(ins)}, {len(outs)}, {1 if f["f32"] else 0}, '
            f"{{{ik}}}, {{{ok}}}, {{{on}}}, call_{name}}},"
        )
    lines += [
        "static const rmx_entry RMX_TABLE[] = {",
        *rows,
        "};",
        "#define RMX_COUNT (sizeof RMX_TABLE / sizeof RMX_TABLE[0])",
        "",
        *slice_table(funcs),
        "#endif",
        "",
    ]
    return "\n".join(lines)


def describe(t: str, n: str, doc: str) -> str:
    """Return one help line for a parameter."""
    unit = "unitless real" if t in ("double", "float") else "unitless integer"
    return f"%     {n}  {KINDS[t][1]}, {unit} ({doc})"


def wrapper(name: str, f: dict) -> str:
    """Return the text of one wrapper file."""
    shape = split(f["f64"])
    ins, outs = shape or slices(name, f["f64"])[:2]
    names = ", ".join(n for _, n in ins)
    tail = "" if shape else ", varargin{:}"
    signature = names if shape else names + ", varargin"
    call_args = "".join(", " + n for _, n in ins) + tail
    res = outs[0][1] if len(outs) == 1 else "result"
    if len(outs) == 1:
        out_doc = f"%     {res}  array of the input shape, class of the C output"
    else:
        out_doc = "%     result  struct with fields " + ", ".join(n for _, n in outs)
    lines = [
        f"function [{res}, err] = {name}({signature})",
        f"% {name.upper()} {f['doc']}",
        f"%   {res} = ricemath.expmath.{name}({names})",
        "%",
        "%   Inputs:",
    ]
    if not shape:
        out_doc += "; buffers are column vectors, matrices row-major"
    if not shape:
        lines += ["%     varargin  optional struct of explicit C buffer lengths"]
    arg_doc = "scalar or array; arrays broadcast" if shape else "real vector or scalar"
    lines += [describe(t, n, arg_doc) for t, n in ins]
    lines += [
        "%   Outputs:",
        out_doc,
        "%     err  [] on success; C status and detail in the two-output error form",
        "%   Errors:",
        "%     ricemath:expmath:<kind name> with the error detail text; a single",
        "%     input gives the _f32 export and single results.",
        "%",
        f"%   {COPYRIGHT}",
        "    if nargout < 2",
        f"        {res} = ricemath_expmath_call('{name}'{call_args});",
        "    else",
        f"        [{res}, err] = ricemath_expmath_call('{name}'{call_args});",
        "    end",
        "end",
        "",
    ]
    return "\n".join(lines)


def version_wrapper() -> str:
    """Return the wrapper of the version command."""
    return "\n".join(
        [
            "function v = version()",
            "% VERSION Return the library version text.",
            "%   v = ricemath.expmath.version()",
            "%",
            "%   Outputs:",
            "%     v  char row, the version of the C library",
            "%   Errors:",
            "%     none",
            "%",
            f"%   {COPYRIGHT}",
            "    v = ricemath_expmath_call('version');",
            "end",
            "",
        ]
    )


def files() -> dict:
    """Return {path: text} for every generated file."""
    funcs = parse(HEADER.read_text())
    out = {
        OUT / "ricemath_expmath_mex_table.h": table(funcs),
        OUT / "miss_hit.cfg": "enable: false\n",
        WRAP / "version.m": version_wrapper(),
    }
    out.update({WRAP / f"{n}.m": wrapper(n, f) for n, f in funcs.items() if n not in HELPERS})
    return out


def skipped() -> list:
    """Return the names left out of the gateway."""
    allf = parse(HEADER.read_text())
    return [n for n in allf if n not in HELPERS and not allf[n]["f64"]]


def main() -> int:
    """Write, check or list."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--check", action="store_true", help="fail with a diff on a stale file")
    ap.add_argument("--list", action="store_true", help="print the bound functions")
    ap.add_argument("--list-skipped", action="store_true", help="print the left-out functions")
    a = ap.parse_args()
    if a.list or a.list_skipped:
        names = (
            skipped()
            if a.list_skipped
            else [n for n in parse(HEADER.read_text()) if n not in HELPERS] + ["version"]
        )
        if names:
            print("\n".join(names))
        return 0
    want = files()
    if a.check:
        bad = 0
        for p, t in want.items():
            have = p.read_text() if p.exists() else ""
            if have != t:
                bad = 1
                sys.stdout.writelines(
                    difflib.unified_diff(
                        have.splitlines(keepends=True),
                        t.splitlines(keepends=True),
                        f"{p} (file)",
                        f"{p} (generated)",
                    )
                )
        for p in sorted(set(WRAP.glob("*.m")) - set(want)):
            print(f"stale file: {p}")
            bad = 1
        return bad
    WRAP.mkdir(parents=True, exist_ok=True)
    for p, t in want.items():
        p.write_text(t)
    return 0


if __name__ == "__main__":
    sys.exit(main())
