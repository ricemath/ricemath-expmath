"""Tests of tools/bibliography.py on a small sample tree (standard library only).

Run: python3 -I tests/bibliography/run_tests.py
"""

import importlib.util
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location(
    "bibliography", HERE.parent.parent / "tools/bibliography.py"
)
if spec is None or spec.loader is None:
    msg = "tools/bibliography.py"
    raise ImportError(msg)
bib = importlib.util.module_from_spec(spec)
spec.loader.exec_module(bib)

WORKS = '[w1999]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 1999\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [{ work = "w1999", locator = "p. 3", read = "direct", role = "algorithm" }]\n'
    '["beta"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#beta"\n'
    'refs = [{ work = "w1999", locator = "missing", read = "none", role = "algorithm" }]\n'
)
SRC = "/// doc\npub fn alpha() {}\n/// doc\npub fn beta() {}\n"


class Sample:
    """A small tree with a source file, a register and a method page."""

    def __init__(
        self,
        funcs: str = FUNCS,
        gaps: str = "beta\tnot read\n",
        first: str = "beta\n",
        src: str = SRC,
        methods: str | None = None,
    ) -> None:
        """Write the sample files into a new temporary folder."""
        self.root = Path(tempfile.mkdtemp())
        for d in ("src", "docs/bibliography", "docs/methods", "docs/pages", "spec"):
            (self.root / d).mkdir(parents=True)
        (self.root / "src/m.rs").write_text(src)
        (self.root / "docs/bibliography/works.toml").write_text(WORKS)
        (self.root / "docs/bibliography/functions.toml").write_text(funcs)
        (self.root / "docs/bibliography/first-gaps.txt").write_text(first)
        (self.root / "docs/missing-citations.txt").write_text(gaps)
        (self.root / "docs/methods/m.md").write_text(
            methods or "## alpha\n\ntext\n\n## beta\n\ntext\n"
        )

    def errors(self) -> list[str]:
        """Write the generated files, then return the faults of the check."""
        works, funcs, gaps, _ = bib.load(self.root)
        pub = bib.public_functions(self.root)
        for rel, text in bib.outputs(self.root, works, funcs, gaps, pub).items():
            (self.root / rel).write_text(text)
        return bib.check(self.root)

    def close(self) -> None:
        """Remove the temporary folder."""
        shutil.rmtree(self.root)


class Checks(unittest.TestCase):
    """One test for each failure of the check."""

    def run_sample(self, **kw: str) -> tuple[Sample, list[str]]:
        """Build a sample, write its generated files and check it."""
        s = Sample(**kw)
        self.addCleanup(s.close)
        return s, s.errors()

    def test_good_sample_passes(self) -> None:
        """Good sample passes."""
        assert self.run_sample()[1] == []

    def test_function_without_entry_fails_and_names_it(self) -> None:
        """Function without entry fails and names it."""
        _, e = self.run_sample(src=SRC + "pub fn gamma() {}\n")
        assert any(x.startswith("gamma:") and "no entry" in x for x in e), e

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Complete function in gap list fails."""
        _, e = self.run_sample(gaps="alpha\tx\nbeta\tnot read\n", first="alpha\nbeta\n")
        assert any(x.startswith("alpha:") and "complete" in x for x in e), e
        _, e = self.run_sample(gaps="", first="")
        assert any(x.startswith("beta:") and "not complete" in x for x in e), e

    def test_gap_not_in_first_gaps_fails(self) -> None:
        """Gap not in first gaps fails."""
        _, e = self.run_sample(first="")
        assert any(x.startswith("beta:") and "first-gaps" in x for x in e), e

    def test_unknown_function_name_fails(self) -> None:
        """Unknown function name fails."""
        _, e = self.run_sample(
            funcs=FUNCS + '["ghost"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n'
        )
        assert any(x.startswith("ghost:") for x in e), e

    def test_ref_to_unknown_work_fails(self) -> None:
        """Ref to unknown work fails."""
        _, e = self.run_sample(
            funcs=FUNCS.replace(
                'work = "w1999", locator = "p. 3"', 'work = "nope", locator = "p. 3"'
            )
        )
        assert any("nope" in x for x in e), e

    def test_via_without_via_key_fails(self) -> None:
        """Via without via key fails."""
        _, e = self.run_sample(funcs=FUNCS.replace('read = "direct"', 'read = "via"'))
        assert any("via" in x and x.startswith("alpha:") for x in e), e

    def test_missing_heading_fails(self) -> None:
        """Missing heading fails."""
        _, e = self.run_sample(methods="## beta\n\ntext\n")
        assert any(x.startswith("alpha:") and "heading" in x for x in e), e

    def test_direct_ref_without_locator_fails(self) -> None:
        """Direct ref without locator fails."""
        _, e = self.run_sample(funcs=FUNCS.replace('locator = "p. 3"', 'locator = "missing"'))
        assert any(x.startswith("alpha:") and "locator" in x for x in e), e

    def test_made_file_is_written_not_compared(self) -> None:
        """A stale made file is rewritten by the check and is not a fault."""
        s, e = self.run_sample()
        assert not e
        page = s.root / "docs/pages/bibliography.md"
        page.write_text("old\n")
        assert not bib.check(s.root)
        assert page.read_text() != "old\n"

    def test_spec_read_may_not_exceed_register(self) -> None:
        """Spec read may not exceed register."""
        s, _ = self.run_sample()
        (s.root / "spec/a.yaml").write_text("citations:\n  - work: w1999\n    read: direct\n")
        assert bib.spec_check(s.root, *bib.load(s.root)[:2]) == []
        (s.root / "spec/a.yaml").write_text(
            "citations:\n  - work: w1999\n    read: direct\n  - work: zz\n    read: none\n"
        )
        assert bib.spec_check(s.root, *bib.load(s.root)[:2])

    def test_same_as_follows_plain_function(self) -> None:
        """Same as follows plain function."""
        f = FUNCS + '["alpha_batch"]\nkind = "same-as"\nof = "alpha"\n'
        _, e = self.run_sample(funcs=f, src=SRC + "pub fn alpha_batch() {}\n")
        assert not e


if __name__ == "__main__":
    result = unittest.TextTestRunner().run(unittest.defaultTestLoader.loadTestsFromTestCase(Checks))
    sys.exit(not result.wasSuccessful())
