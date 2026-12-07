"""Build a platform wheel of pyrmexpmath with the C library of capi/ inside."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

ROOT = Path(__file__).resolve().parent.parent
LIBRARIES = {
    "darwin": "libricemath_expmath_capi.dylib",
    "win32": "ricemath_expmath_capi.dll",
}


def library_name() -> str:
    """Name the C shared library file for this platform."""
    return LIBRARIES.get(sys.platform, "libricemath_expmath_capi.so")


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it and its header into pyrmexpmath/_lib/."""

    def run(self) -> None:
        """Run the normal Python build, then add the native files."""
        super().run()
        # The manifest path makes cargo build in the repository root found from this file.
        self.spawn(
            [
                "cargo",
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                str(ROOT / "Cargo.toml"),
                "-p",
                "ricemath-expmath-capi",
            ]
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        destination = Path(self.build_lib) / "pyrmexpmath" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(release / library_name(), destination / library_name())
        shutil.copy2(ROOT / "capi/include/ricemath_expmath.h", destination / "ricemath_expmath.h")


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI, but the library is native."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; use any Python 3 and no ABI."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part: the C library in _lib/."""
        return True


# Build output goes to target/, never into python/, so no build copy of the package is saved.
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)

setup(
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
