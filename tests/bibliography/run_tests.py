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
spec = importlib.util.spec_from_file_location("bibliography", HERE.parent.parent / "tools/bibliography.py")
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
    def __init__(self, funcs=FUNCS, gaps="beta\tnot read\n", first="beta\n", src=SRC, methods=None):
        self.root = Path(tempfile.mkdtemp())
        for d in ("src", "docs/bibliography", "docs/methods", "docs/pages", "spec"):
            (self.root / d).mkdir(parents=True)
        (self.root / "src/m.rs").write_text(src)
        (self.root / "docs/bibliography/works.toml").write_text(WORKS)
        (self.root / "docs/bibliography/functions.toml").write_text(funcs)
        (self.root / "docs/bibliography/first-gaps.txt").write_text(first)
        (self.root / "docs/missing-citations.txt").write_text(gaps)
        (self.root / "docs/methods/m.md").write_text(methods or "## alpha\n\ntext\n\n## beta\n\ntext\n")

    def errors(self, write=True):
        if write:
            works, funcs, gaps, _ = bib.load(self.root)
            for rel, text in bib.outputs(self.root, works, funcs, gaps, bib.public_functions(self.root)).items():
                (self.root / rel).write_text(text)
        return bib.check(self.root)

    def close(self):
        shutil.rmtree(self.root)


class Checks(unittest.TestCase):
    def run_sample(self, **kw):
        s = Sample(**kw)
        self.addCleanup(s.close)
        return s, s.errors()

    def test_good_sample_passes(self):
        self.assertEqual(self.run_sample()[1], [])

    def test_function_without_entry_fails_and_names_it(self):
        _, e = self.run_sample(src=SRC + "pub fn gamma() {}\n")
        self.assertTrue(any(x.startswith("gamma:") and "no entry" in x for x in e), e)

    def test_complete_function_in_gap_list_fails(self):
        _, e = self.run_sample(gaps="alpha\tx\nbeta\tnot read\n", first="alpha\nbeta\n")
        self.assertTrue(any(x.startswith("alpha:") and "complete" in x for x in e), e)

    def test_gap_not_in_first_gaps_fails(self):
        _, e = self.run_sample(first="")
        self.assertTrue(any(x.startswith("beta:") and "first-gaps" in x for x in e), e)

    def test_unread_function_outside_gap_list_fails(self):
        _, e = self.run_sample(gaps="", first="")
        self.assertTrue(any(x.startswith("beta:") and "not complete" in x for x in e), e)

    def test_unknown_function_name_fails(self):
        _, e = self.run_sample(funcs=FUNCS + '["ghost"]\nkind = "algorithm"\nmethod = "docs/methods/m.md#alpha"\n')
        self.assertTrue(any(x.startswith("ghost:") for x in e), e)

    def test_ref_to_unknown_work_fails(self):
        _, e = self.run_sample(funcs=FUNCS.replace('work = "w1999", locator = "p. 3"', 'work = "nope", locator = "p. 3"'))
        self.assertTrue(any("nope" in x for x in e), e)

    def test_via_without_via_key_fails(self):
        _, e = self.run_sample(funcs=FUNCS.replace('read = "direct"', 'read = "via"'))
        self.assertTrue(any("via" in x and x.startswith("alpha:") for x in e), e)

    def test_missing_heading_fails(self):
        _, e = self.run_sample(methods="## beta\n\ntext\n")
        self.assertTrue(any(x.startswith("alpha:") and "heading" in x for x in e), e)

    def test_direct_ref_without_locator_fails(self):
        _, e = self.run_sample(funcs=FUNCS.replace('locator = "p. 3"', 'locator = "missing"'))
        self.assertTrue(any(x.startswith("alpha:") and "locator" in x for x in e), e)

    def test_stale_written_file_fails(self):
        s, e = self.run_sample()
        self.assertEqual(e, [])
        (s.root / "docs/pages/bibliography.md").write_text("old\n")
        self.assertTrue(any("differs" in x for x in bib.check(s.root)))

    def test_spec_read_may_not_exceed_register(self):
        s, _ = self.run_sample()
        (s.root / "spec/a.yaml").write_text("citations:\n  - work: w1999\n    read: direct\n")
        self.assertEqual(bib.spec_check(s.root, *bib.load(s.root)[:2]), [])
        (s.root / "spec/a.yaml").write_text("citations:\n  - work: w1999\n    read: direct\n  - work: zz\n    read: none\n")
        self.assertTrue(bib.spec_check(s.root, *bib.load(s.root)[:2]))

    def test_same_as_follows_plain_function(self):
        f = FUNCS + '["alpha_batch"]\nkind = "same-as"\nof = "alpha"\n'
        _, e = self.run_sample(funcs=f, src=SRC + "pub fn alpha_batch() {}\n")
        self.assertEqual(e, [])


if __name__ == "__main__":
    unittest.main(argv=sys.argv[:1])
