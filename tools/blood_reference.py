"""Build an offline oracle from the locked, unchanged private libm sources."""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    """Preserve private visibility by including each source in its own Rust module."""
    metadata = json.loads(
        subprocess.check_output(
            [
                "/usr/bin/env",
                "cargo",
                "metadata",
                "--offline",
                "--locked",
                "--format-version",
                "1",
            ],
            cwd=ROOT,
            text=True,
        )
    )
    package = next(p for p in metadata["packages"] if p["name"] == "libm")
    if package["version"] != "0.2.16":
        message = "Blood kernel replay requires the locked libm 0.2.16"
        raise SystemExit(message)
    source = Path(package["manifest_path"]).parent / "src/math"
    target = ROOT / "target/blood"
    target.mkdir(parents=True, exist_ok=True)
    macros = (source / "mod.rs").read_text()
    start = macros.index("#[cfg(debug_assertions)]\nmacro_rules! i")
    stop = macros.index("// `support` may be public")
    combine = (
        "fn combine_words(hi: u32, lo: u32) -> f64 "
        "{ f64::from_bits((u64::from(hi) << 32) | u64::from(lo)) }"
    )
    code = ["use libm::{exp, expf, floor, scalbn};", combine, macros[start:stop]]
    names = [
        "k_cos",
        "k_cosf",
        "exp",
        "k_expo2",
        "expf",
        "k_expo2f",
        "expo2",
        "k_sin",
        "k_sinf",
        "k_tan",
        "k_tanf",
        "rem_pio2_large",
        "rem_pio2",
        "rem_pio2f",
    ]
    for name in (name for name in names if name not in {"exp", "expf"}):
        text = (source / (name + ".rs")).read_text()
        original = source / (name + ".rs")
        if text.startswith("#![allow(unused_unsafe)]"):
            # An inner attribute cannot sit inside include!; the body is otherwise unchanged.
            original = target / (name + ".rs")
            original.write_text(text.split("\n", 1)[1])
        path = json.dumps(str(original))
        module = f"#[allow(unused_unsafe)] mod m_{name} {{ include!({path}); }}"
        code.extend((module, f"use m_{name}::{name};"))
    cases = json.dumps(str(ROOT / "examples/blood_kernel_cases/mod.rs"))
    code.append(f"include!({cases});")
    file = target / "reference.rs"
    file.write_text("\n".join(code) + "\n")
    deps_root = Path(metadata["target_directory"])
    candidates = list(deps_root.glob("debug/**/liblibm-*.rlib"))
    libraries = sorted(candidates, key=lambda p: p.stat().st_mtime)
    if not libraries:
        message = "build the blood_table example before the reference oracle"
        raise SystemExit(message)
    print(libraries[-1])


if __name__ == "__main__":
    main()
