# Bibliography register

Two files describe the sources of the public functions. The tool `tools/bibliography.py` checks them
(`--check`, in `tools/gate.sh`) and writes the pages (`--write`).

- `works.toml`: one table for each work, named by first author and year, such as `[ferguson1999]`.
  Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when
  they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked`
  says where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function (`["name"]` or `["Type::method"]`). Keys: `kind`
  (published, textbook, derived, definition, algorithm, constants, same-as), `method`
  (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`), `note`.
  `read` is `direct`, `via` (then `via` names the work that was read) or `none`. `role` is formula,
  algorithm, constants, range or see-also. A same-as entry has `of` (the plain function) and no refs.
  A definition or derived entry sets `derivation = true` only when its section holds the full derivation.
- `docs/methods/<module>.md`: one section for each function that is not same-as: what it calculates, the
  steps that the code does, the range and the errors, and the source.
- `docs/missing-citations.txt`: `name<TAB>reason` for each function that is not complete. `first-gaps.txt`
  holds the names at the start; the gap list may only get shorter.

A function is complete when it is a definition or derived with its full derivation in its section, or
when it has one ref with a locator and `read` direct or via, or when it is same-as a complete function.
A work that nobody read has `read: none` and `locator: "missing"`. Do not write a page, a locator or a
fact that you did not read. A function whose only source is a paid standard stays in the gap list with the
reason "only a paid standard; closed by the owner's decision of 2026-12-25".
