# Bibliography register

Every public function shows its source and its method. A gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, such as `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`; when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked and the date, or "no". Publication data are not proof that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`, `refs` = list of `{work, locator, read, via, role}`, `note`.
  - `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  - `role` is formula, algorithm, constants, range or see-also.
  - `kind` is published, textbook, derived, definition, algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form; `of` = the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.
- `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the **Sources** line of each section of `docs/pages/functions.md` and one line of `README.md` are written by `tools/bibliography.py --write`. Never edit them by hand.

## Complete

A function is complete when it is: definition or derived, with the definition or a full derivation in its method section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read = "none"` and `locator = "missing"`.

## Rules for sources

Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard, a draft or a copy of one. A function whose only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the owner's decision of 2026-12-25". Write "the formula is published in ...".

## Commands

- `python3 -I tools/bibliography.py --check` fails, with the name and what to write. `tools/gate.sh` runs it.
- `python3 -I tools/bibliography.py --write` makes the generated files.
