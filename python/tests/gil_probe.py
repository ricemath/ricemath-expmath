"""Print the state of the GIL before and after the import of the package, in a fresh process."""

import importlib
import json
import sys


def main() -> None:
    """Print the two values of `sys._is_gil_enabled()` as a JSON list."""
    check = getattr(sys, "_is_gil_enabled", lambda: True)
    before = check()
    importlib.import_module("pyrmathexpmath")
    print(json.dumps([before, check()]))


if __name__ == "__main__":
    main()
