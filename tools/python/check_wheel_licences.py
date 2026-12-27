"""Check that each wheel in a folder carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each .whl file in FOLDER must hold, under *.dist-info/licenses/, one copy of LICENSE-MIT,
LICENSE-APACHE and NOTICE that equals the root file. Line ends are compared after CRLF is
made LF, because Windows can change them. The script stops with exit status 1 at the first
wheel that does not match, and when FOLDER holds no wheel.
"""

import sys
import zipfile
from pathlib import Path

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]


def normalise(data: bytes) -> bytes:
    """Return the bytes with every CRLF line end made LF."""
    return data.replace(b"\r\n", b"\n")


def check_wheel(wheel_path: Path, root: Path = ROOT) -> list[str]:
    """Return the problems of one wheel; an empty list means it is good."""
    problems = []
    with zipfile.ZipFile(wheel_path) as wheel:
        names = wheel.namelist()
        for name in LICENCE_FILES:
            want = normalise((root / name).read_bytes())
            members = [
                m for m in names
                if m.count("/") >= 1
                and m.split("/", 1)[0].endswith(".dist-info") is False
                and "/licenses/" in m
                and m.rsplit("/", 1)[1] == name
                and ".dist-info/licenses/" in m
            ]
            if len(members) != 1:
                problems.append(f"{wheel_path.name}: want one {name} under *.dist-info/licenses/, found {members}")
                continue
            if normalise(wheel.read(members[0])) != want:
                problems.append(f"{wheel_path.name}: {members[0]} differs from the root {name}")
    return problems


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: ERROR: no .whl file in {folder}", file=sys.stderr)
        return 1
    for wheel in wheels:
        problems = check_wheel(wheel)
        if problems:
            for line in problems:
                print(f"check_wheel_licences: ERROR: {line}", file=sys.stderr)
            return 1
        print(f"check_wheel_licences: {wheel.name} carries the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
