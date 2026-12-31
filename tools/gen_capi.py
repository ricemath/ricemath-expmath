"""Generate the C99 interface from the deliberately restricted Rust export syntax."""

import argparse
import json
import re
import runpy
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "capi/src/lib.rs"
HEADER = ROOT / "capi/include/ricemath_expmath.h"
TYPES = {
    "num": "{num}", "num_in": "const {num} *", "num_out": "{num} *",
    "i32": "int32_t", "i32_out": "int32_t *", "i64": "int64_t",
    "i64_in": "const int64_t *", "i64_out": "int64_t *", "u32": "uint32_t",
    "u32_out": "uint32_t *", "u64": "uint64_t", "u64_out": "uint64_t *",
    "size": "size_t", "size_out": "size_t *",
}
FIXED = {
    "rm_expmath_error_kind": ("code: i32", "i32", "int32_t", "int32_t code"),
    "rm_expmath_error_kind_name": ("code: i32", "*const c_char", "const char *", "int32_t code"),
    "rm_expmath_version": ("", "*const c_char", "const char *", "void"),
}
COMMENT = """/*
 * Result code: 0, or kind + 256 * (position + 1). Position is the zero-based
 * C parameter position: inputs, lengths and output pointers all count.
 * The kind alone is returned when no parameter applies.
 * Kinds: 0 ok, 1 invalid_input, 2 no_value, 3 null_pointer, 4 panic,
 * 5 unknown_error.
 * Types: double and float interfaces; integers keep their width.
 * Constant codes: PI=0, E=1, LN2=2, LN10=3, SQRT2=4, SQRT3=5,
 * GOLDEN_RATIO=6, EULER_GAMMA=7, CATALAN=8, ZETA3=9, KHINCHIN=10, GLAISHER=11.
 * Buffers use a pointer and a length <name>_len. Null is an error even at
 * length 0; an empty buffer has a non-null pointer and length 0. Buffers
 * must not overlap. After a core error, buffers may hold what the core wrote.
 * Each core error name names a C parameter; a buffer names its pointer position.
 * Except detail, each pointer must be non-null: the first null in parameter
 * order gives kind 3 with its position, before every other check. Non-null
 * pointers must be aligned and valid for their lengths; outputs writable.
 * Buffer sizes must fit in isize. An error writes no single output value.
 * The caller may pass its own rm_expmath_error_detail last; null is allowed
 * and never causes a null pointer error. The library writes it once for every
 * outcome (all zero on success) and stores nothing. Use one struct for each
 * call in progress, with no overlap with another argument. Numeric validity
 * bits and numeric fields stay zero; field and reason are bounded UTF-8,
 * NUL-terminated and zero-filled after the text.
 * No stored state: calls with different outputs can run at the same time.
 * Returned strings are static and must not be freed.
 */"""


def fail(line: int, text: str) -> NoReturn:
    """Reject unsupported syntax with its source location and text."""
    message = f"capi/src/lib.rs:{line}: unsupported or duplicate declaration: {text}"
    raise ValueError(message)


def claim(name: str, names: set[str], line: int, text: str) -> None:
    """Reserve a unique C identifier across all declarations."""
    if name in names:
        fail(line, text)
    names.add(name)


def block(lines: list[str], start: int) -> int:
    """Find a brace-delimited item without counting strings or line comments."""
    depth = 0
    opened = False
    for end in range(start, len(lines)):
        code = re.sub(r'"(?:\\.|[^"\\])*"|//.*', "", lines[end])
        opened = opened or "{" in code
        depth += code.count("{") - code.count("}")
        if opened and depth == 0:
            return end
    fail(start + 1, lines[start])


def macro(lines: list[str], start: int, end: int, name: str) -> None:
    """Validate forwarding arms and the emitted error-detail argument."""
    forwards = {
        "export": [
            "export_single! { @impl $doc, $f64, $body, f64, $($param: $ty),* }",
            "export_single! { @impl $doc, $f32, $body, f32, $($param: $ty),* }",
        ],
        "export_single": ["export_single! { @impl $doc, $name, $body, f64, $($param: $ty),* }"],
    }
    expected = forwards[name].copy()
    signatures = 0
    for index in range(start, end + 1):
        text = lines[index].strip()
        if text.startswith("export_single!"):
            if text not in expected:
                fail(index + 1, lines[index])
            expected.remove(text)
        if "extern" in text and "fn " in text:
            if text != ('pub unsafe extern "C" fn $name($($param: ty!($ty, $t)),*, '
                        "detail: *mut RmExpmathErrorDetail) -> i32 {"):
                fail(index + 1, lines[index])
            signatures += 1
    arms = sum("=> {" in text for text in lines[start:end + 1])
    if expected or signatures != int(name == "export_single") or arms != (2 if signatures else 1):
        fail(start + 1, lines[start])


def structure(lines: list[str], start: int, end: int) -> list[str]:
    """Translate the sole permitted repr(C) struct and all its fields."""
    fields = {"i32": "int32_t", "u32": "uint32_t", "u64": "uint64_t", "f64": "double"}
    output = ["typedef struct rm_expmath_error_detail {"]
    opened = False
    seen: set[str] = set()
    for index in range(start + 1, end):
        text = lines[index].strip()
        if text.startswith(("///", "#[derive(")):
            continue
        if text == "pub struct RmExpmathErrorDetail {" and not opened:
            opened = True
            continue
        match = re.fullmatch(r"pub (\w+): (i32|u32|u64|f64|\[c_char; (?:32|128)\]),", text)
        if not opened or not match:
            fail(index + 1, lines[index])
        name, kind = match.groups()
        claim(name, seen, index + 1, text)
        ctype = fields.get(kind, "char")
        suffix = f"[{kind[9:-1]}]" if kind.startswith("[") else ""
        output.append(f"    {ctype} {name}{suffix};")
    if not opened or not seen:
        fail(start + 1, lines[start])
    return [*output, "} rm_expmath_error_detail;"]


def exports(text: str, line: int, names: set[str]) -> list[str]:
    """Parse a complete export invocation, rejecting every unknown type or shape."""
    match = re.fullmatch(r'(export|export_single)! \{ ("(?:\\.|[^"\\])*")'
                         r", (\w+), (?:(\w+), )?(\w+), (.+) \}", text)
    if not match:
        fail(line, text)
    shape, doc, first, second, _body, params = match.groups()
    if (shape == "export") != (second is not None):
        fail(line, text)
    arguments = []
    parameters = {"detail"}
    for param in params.split(", "):
        parsed = re.fullmatch(r"(\w+): (\w+)", param)
        if not parsed or parsed[2] not in TYPES:
            fail(line, text)
        claim(parsed[1], parameters, line, text)
        arguments.append((parsed[1], TYPES[parsed[2]]))
    try:
        sentence = json.loads(doc).replace("*/", "* /")
    except ValueError:
        fail(line, text)
    output = [f"/* {sentence} */"]
    for name, num in ((first, "double"), *(((second, "float"),) if second else ())):
        if not re.fullmatch(r"rm_expmath_\w+", name):
            fail(line, text)
        claim(name, names, line, text)
        args = [f"{kind.format(num=num)}{'' if kind.endswith('*') else ' '}{arg}"
                for arg, kind in arguments]
        args.append("rm_expmath_error_detail *detail")
        output.append(f"int32_t {name}({', '.join(args)});")
    return output


def fixed_function(signature: str, number: int, names: set[str]) -> tuple[str, str]:
    """Validate a fixed function's actual Rust signature before declaring it."""
    match = re.fullmatch(r'pub extern "C" fn (\w+)\((.*)\) -> (.+) \{', signature)
    if not match or match[1] not in FIXED or match.groups()[1:] != FIXED[match[1]][:2]:
        fail(number, signature)
    name = match[1]
    claim(name, names, number, signature)
    _, _, result, args = FIXED[name]
    return name, f"{result}{'' if result.endswith('*') else ' '}{name}({args});"


def generate(source: str) -> str:
    """Read every supported ABI item and render the deterministic C header."""
    lines = source.split("#[cfg(test)]", 1)[0].splitlines()
    constants: list[str] = []
    structs: list[str] = []
    declarations: list[str] = []
    fixed: dict[str, str] = {}
    names: set[str] = set()
    macros: set[str] = set()
    index = 0
    while index < len(lines):
        text = lines[index]
        number = index + 1
        if match := re.match(r"macro_rules! (\w+) \{", text):
            end = block(lines, index)
            if match[1] in {"export", "export_single"}:
                claim(match[1], macros, number, text)
                macro(lines, index, end, match[1])
            index = end
        elif text.lstrip().startswith("pub const RM_"):
            match = re.fullmatch(r"pub const (RM_\w+): (i32|u32) = (\d+);", text)
            if not match or (match[2] == "u32" and not match[1].startswith("RM_EXPMATH_DETAIL_")):
                fail(number, text)
            claim(match[1], names, number, text)
            constants.append(f"#define {match[1]} {match[3]}{'u' if match[2] == 'u32' else ''}")
        elif text.lstrip().startswith("#[repr(C)]"):
            end = block(lines, index)
            claim("rm_expmath_error_detail", names, number, text)
            structs = structure(lines, index, end)
            index = end
        elif re.match(r"(?:\w+::)*\w+\s*!", text) or re.match(r"\s+export(?:_single)?\s*!", text):
            declarations.extend(exports(text, number, names))
        elif text.strip() == "#[unsafe(no_mangle)]":
            signature = lines[index + 1] if index + 1 < len(lines) else ""
            name, declaration = fixed_function(signature, number, names)
            fixed[name] = declaration
        index += 1
    if fixed.keys() != FIXED.keys() or macros != {"export", "export_single"} or not structs:
        fail(len(lines), "missing fixed function, export macro or error-detail struct")
    return "\n".join([
        "/* @generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
        "#ifndef RICEMATH_EXPMATH_H", "#define RICEMATH_EXPMATH_H",
        "#include <stddef.h>", "#include <stdint.h>", "#ifdef __cplusplus",
        'extern "C" {', "#endif", "", COMMENT, "", *constants, "", *structs, "",
        *(fixed[name] for name in FIXED), *declarations, "", "#ifdef __cplusplus",
        "}", "#endif", "#endif", "",
    ])


def main() -> int:
    """Write the header, or check it without changing any file."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="reject a missing or stale header")
    args = parser.parse_args()
    try:
        header = generate(SOURCE.read_text(encoding="utf-8"))
        forms = runpy.run_path(str(ROOT / "tools/gen_capi_forms.py"))
        rust, declarations = forms["generate"](header)
        header = header.replace(
            "#ifdef __cplusplus\n}\n", declarations + "\n\n#ifdef __cplusplus\n}\n"
        )
        generated = ROOT / "capi/src/number_forms.rs"
        if args.check:
            if not generated.is_file() or generated.read_text(encoding="utf-8") != rust:
                print("capi/src/number_forms.rs: missing or not current", file=sys.stderr)
                return 1
        else:
            generated.write_text(rust, encoding="utf-8")
        if args.check:
            if not HEADER.is_file() or HEADER.read_bytes() != header.encode("utf-8"):
                print("capi/include/ricemath_expmath.h: missing or not current", file=sys.stderr)
                return 1
        else:
            HEADER.parent.mkdir(parents=True, exist_ok=True)
            HEADER.write_text(header, encoding="utf-8")
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
