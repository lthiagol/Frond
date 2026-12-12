# frond — notes for agents

Read-only Obsidian-style terminal markdown viewer, a Rust workspace:
`engine` (vendored leaf renderer), `vault` (index, links, `.base`, git, the
one guarded write), `app` (the TUI), `testkit` (test helpers).

## Build and test

- Gate: `make check` = fmt, clippy `-D warnings`, `cargo test --workspace`,
  pty smoke suites (`uv run --with pyte`, slow). Fast loop: `make test`.
- Try it: `cargo run -p frond -- --vault testvault`.

## Docs

- `SPEC.md` is normative: a behaviour change updates its line in the same
  change. A rule that is missing gets reported, not invented.
- `docs/TESTVAULT.md`: which sample-vault note holds which feature.
- `docs/COLORS.md`: theme roles and why. `crates/engine/VENDORED.md`:
  every deviation from upstream leaf. Change the engine only with an entry.
- Process: `TODO.md` (state) and `CHANGELOG.md` `[Unreleased]` (every user-visible change) belong to the
  orchestrator. Builders never commit.

## Judgment

- One home per rule. A comment points at the rule's owner instead of
  restating it. Find other copies by grep, never by line number.
- Assert end positions, not motion: "it moved" cannot catch "it stops short".
- One concern per module under `crates/app/src/`. A large suite goes in
  `<module>/tests.rs`. Comments say why, not what.

(Enforced, so not restated here: no vault writes outside the toggle (clippy.toml),
doc enumerations (doc_sync tests), workspace deps and the smoke list
(testkit/tests/workspace.rs), one gate at a time (make smoke lock), and engine/testvault boundaries (CI).)
