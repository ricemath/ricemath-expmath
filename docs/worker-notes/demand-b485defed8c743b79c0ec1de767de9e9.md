I inspected the retained failure and found the README page mark is no longer the final content.
The worked examples page already has three examples; README links to it after the required page mark.
I will move that link before the mark, then run the focused Rust README and page example checks.
Moved the examples link ahead of the required final README marker; next run focused tests.
Focused Rust tests passed: doc_examples (31), readme_for_users (6), worked_examples (4); tools/check_pages.py reports pages ok.
The README now ends with the required marker after the worked examples link; git diff --check is clean.
