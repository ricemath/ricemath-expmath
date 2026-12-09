"""Check GitHub workflow action pins without any network access.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit that does not
exist (aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b), or when a `uses: owner/repo@<ref>`
line has a ref that is not 40 lowercase hex characters.

Usage: python3 -I tools/check_action_pins.py [--self-test]
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
FULL_SHA = re.compile(r"[0-9a-f]{40}")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of error strings for one workflow file's text."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        if BAD_PYPI_PIN in line:
            errors.append(
                f"{name}:{number}: pypa/gh-action-pypi-publish is pinned to "
                f"{BAD_PYPI_PIN}, a commit that does not exist; "
                f"use {GOOD_PYPI_PIN} # v1.14.3"
            )
            continue
        match = USES.match(line)
        if match and not FULL_SHA.fullmatch(match.group(2)):
            errors.append(
                f"{name}:{number}: action {match.group(1)} ref is not "
                "a 40 lowercase hex commit sha"
            )
    return errors


def self_test() -> None:
    """Run the three self-test cases: bad pin, short sha, correct file."""
    good = f"    - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI_PIN} # v1.14.3\n"
    bad_pin = f"    - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n"
    short = "    - uses: actions/checkout@v4\n"
    failures = []
    if not check_text("bad-pin.yml", bad_pin):
        failures.append("bad pin was not rejected")
    if not check_text("short.yml", short):
        failures.append("short sha was not rejected")
    if check_text("good.yml", good):
        failures.append("correct file was rejected")
    if failures:
        raise SystemExit("check_action_pins self-test: " + "; ".join(failures))
    print("check_action_pins self-test: 3 cases passed")


def main() -> None:
    """Check every workflow file under .github/workflows."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    errors = []
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    if errors:
        raise SystemExit("\n".join(errors))


if __name__ == "__main__":
    main()
