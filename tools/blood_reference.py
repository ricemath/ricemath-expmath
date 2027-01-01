"""Build an offline oracle from the locked, unchanged private libm sources."""

import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    """Preserve private visibility by including each source in its own Rust module."""
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--locked", "--format-version", "1"],
        cwd=ROOT, text=True))
    package = next(p for p in metadata["packages"] if p["name"] == "libm")
    if package["version"] != "0.2.16":
        message = "Blood kernel replay requires the locked libm 0.2.16"
        raise SystemExit(message)
    source = Path(package["manifest_path"]).parent / "src/math"
    target = ROOT / "target/blood"
    target.mkdir(parents=True, exist_ok=True)
    # These selection hooks expose the plain path only; source files stay unchanged.
    code = ["macro_rules! select_implementation { ($($t:tt)*) => {}; }",
            "macro_rules! force_eval { ($e:expr) => { let _ = core::hint::black_box($e); }; }",
            "use libm::{scalbn, scalbnf};"]
    names = ["k_cos", "k_cosf", "exp", "k_expo2", "expf", "k_expo2f",
             "k_sin", "k_sinf", "k_tan", "k_tanf"]
    for name in names:
        path = json.dumps(str(source / (name + ".rs")))
        code.append(f"mod m_{name} {{ include!({path}); }}")
        code.append(f"use m_{name}::{name};")
    cases = json.dumps(str(ROOT / "examples/blood_kernel_cases/mod.rs"))
    code.append(f"include!({cases});")
    file = target / "reference.rs"
    file.write_text("\n".join(code) + "\n")
    deps_root = Path(metadata["target_directory"])
    candidates = list(deps_root.glob("**/debug/deps/liblibm-*.rlib"))
    deps = candidates[0].parent if candidates else deps_root / "debug/deps"
    libraries = sorted(deps.glob("liblibm-*.rlib"), key=lambda p: p.stat().st_mtime)
    if not libraries:
        message = "build the blood_table example before the reference oracle"
        raise SystemExit(message)
    subprocess.run(["nice", "-n", "10", "rustc", "--edition=2024", "-Awarnings",
                    "-C", "opt-level=0", "--extern", f"libm={libraries[-1]}",
                    "-L", f"dependency={deps}", str(file), "-o", str(target / "reference")],
                   cwd=ROOT, check=True)


if __name__ == "__main__":
    main()
