# The sample vault (`testvault/`)

One lorem-ipsum vault that covers every feature frond renders or indexes.
Tests read it or copy it; nothing writes into it.

- **Read in place:** `crates/vault/tests/testvault.rs` indexes it and pins
  its index and `.base` facts; that file, not this one, is the list of
  facts. The unit tests read it through `testvault_root()`
  (`crates/testkit/src/lib.rs`). Rendering and screen facts are not pinned
  by a Rust test yet; only the smoke suites (`scripts/smoke_m*.py`) assert
  them, on a copy.
- **Copy before mutating:** a test that writes (a checkbox toggle, a file
  edit for the watcher, `git init`) takes a copy:
  - Rust: `copy_testvault(name)` in `crates/testkit/src/lib.rs`
  - Python: `copy_testvault(name)` in `scripts/smoke_tmp.py`
  - The Rust and Python copies keep `links/alpha-link.md` as a symlink to
    `../alpha.md`, so a copy edits the same way the checkout does.
- **A vault with no `index.md`:** a copy with `index.md` removed.
- **Several vaults:** one copy per vault. The sidebar header shows a copy's
  folder name, so the test names each copy for its marker
  (`scripts/smoke_m7.py`).
- **No vault, a missing vault:** the test builds its own config.
- **Git:** the vault has no `.git`. A test that needs a repository copies
  the vault and `git init`s the copy.
- **Dates:** the index's only clock-dependent results are the `.base`
  date windows, and those are pinned with sentinels: `2999-…` is inside
  any window, `2000-…` is outside any window. The base test passes a
  fixed `today`.

Whole-vault behaviour (the index, the tree, links, search, `.base` views,
repository state, the smoke suites) reads or copies `testvault/`. Unit
tests of app state and rendering, and single-file edge cases, keep minimal
inline fixtures.

## Layout

```
testvault/
  index.md                      entry note (`# Lorem Index`): links, tasks, "needle", broken link
  alpha.md                      headings 1-4, table, rust fence, frontmatter
  gamma.md                      root gamma (the ambiguous "gamma" in the root)
  notes.txt                     plain text: not indexed
  .obsidian/app.json            hidden: not indexed
  .trash/deleted.md             hidden note: not indexed
  archive/                      superseded, archived, old note
  projects/                     beta, gamma, long name (scroll end marker), blocked, roadmap, pilot, launch
  projects/clients/acme/        nested: kickoff, contract
  tasks/                        tasks.md, tasks.base
  docs/                         dup (one), guide, math, rendering
  refs/                         dup (two)
  diagrams/                     flow, sequence, pie (mermaid)
  reading/long-read.md          120 paragraphs: scrolling
  edge/                         CRLF, BOM, unterminated fence, no frontmatter
  links/alpha-link.md           file symlink to ../alpha.md
  dashboards/                   projects.base, fail-open.base
```

The vault has 30 notes (the symlink counts), 3 `.base` files and one
folder per feature. The sidebar header shows the directory's name
(`testvault` in the checkout; a copy shows its own name).

What each note holds is in the note itself (`grep -r testvault/`).
