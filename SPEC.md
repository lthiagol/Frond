# frond — v1 Spec

Read-only Obsidian-style TUI for Markdown vaults. Humans read; agents write.
Rendering engine: leaf's markdown module, vendored as a library.

This file holds what code cannot show: goals, invariants, design decisions
and their reasons, and the user-facing contract. Exact behaviour that a test
already pins lives in the test; read it there.

## Goals / Non-goals

**v1 goals**

- Read the vault comfortably: sidebar, wikilink navigation, tags, search, backlinks
- Live reload when agents edit notes (vault-wide watch)
- Git sync status in the status bar (read-only)

**Non-goals (v1)**

- Editing. The one exception is the guarded checkbox toggle ("Guarded
  writes"); free text, renames and every other edit stay out of scope.
- Graph view, canvas, embeds `![[...]]`; `.base` card views, arbitrary
  formulas, and editing (the table subset is below)

## Data flow

1. Startup. The vault root is `--vault`, else (no file argument, two or
   more `[vaults]` entries) the one chosen in the vault picker, else the
   config's `vault` key, else the only `[vaults]` entry, else (with a file
   argument) the current directory; with none, the picker opens on its path
   entry and recent paths. A `--vault`/`vault` value that names a
   `[vaults]` entry resolves to its path; anything else is a path (`./work`
   means the directory when an entry `work` exists). A chosen path that is
   not a directory stops before the terminal changes: one line,
   `error: vault not found: <path> (<source>)`, status 2. A file argument
   that cannot be opened: `error: cannot open <path>: <reason>`, status 1.
   Without a file argument the vault opens the session's last note, else
   `index.md`, else no note (sidebar shown and focused). A note that cannot
   be read is skipped with a status-line message: **a vault never fails to
   start for want of a note.**
2. Note opened: wikilinks are preprocessed into `vault://` links, then the
   engine renders.
3. Watch: the open file is polled often (cheap stamp); the whole vault is
   re-walked less often and changed notes reindexed; git status refreshes
   off the UI thread.
4. Wikilink activated: push the current note (with its scroll) on the back
   stack, open the target.

### Wikilink resolution

A target without `/` matches the bare file name (case-insensitive, `.md`
optional); with `/` it matches the vault-relative path, then a path suffix.
An ambiguous name is resolved by proximity (nearest ancestor folder of the
linking note wins). Two equally near candidates are **never guessed
between**: the link is painted in the warning colour and opens a
disambiguation popup. An unresolved link is struck through; activating it
is an error, never a guess.

## Frontmatter

The leading `---` block, with the reader's fence rules (CRLF counts, a BOM
is ignored, an unterminated fence means no frontmatter). `status:` drives
the sidebar glyph, `tags:` the tag view; both list forms give the same
tags, and a `#` comment is not part of a value.

## Layout

```
┌──────────────┬─────────────────────────────────────────┐
│ sidebar      │  rendered note (leaf pipeline)          │
│ tree|tags|   │                                         │
│ outline      │                                         │
├──────────────┴─────────────────────────────────────────┤
│ status bar                                              │
└─────────────────────────────────────────────────────────┘
```

- Sidebar: tree, tags (`t`) or the open note's outline (`o`); optional
  backlinks panel (`b`). Unknown statuses show no glyph; git-changed files
  get a marker. `.base` files are tree rows and open the table view.
- The note sits inside a margin (`margin`, `margin_y`); the scroll range
  follows the visible text rows, not the pane. A `.base` table ignores the
  margins.
- Link hover and the scrollbar-thumb hover are colour only: they never move
  the link focus or the scroll. Mouse capture off (`M`) disables every
  mouse action.
- The optional line-number gutter is a column of its own: text columns do
  not move inside the text area, so links and checkboxes stay put.
- Session memory lives in the app's state dir (`XDG_STATE_HOME/frond`,
  `FROND_SESSION` overrides it), one file per vault: never in the vault.
  An explicit note argument wins over the restore. The outline is never
  persisted.
- **Vault picker** (startup, and `v` in the app): lists the `[vaults]`
  entries, then recent paths, filtered with the quick jumper's match. A
  query starting with `/`, `~` or `.` is a path (`Tab` completes it).
  Recent paths (`recent-vaults`, at most 5) record only vaults opened from
  a typed path or a recent row, not `[vaults]` entries; `last-vault`
  preselects. Both files are the app's own state, never the vault's or the
  config's. A bad entry stays listed and reports in the picker. Switching
  vault in the app is a clean quit of the old vault plus a fresh start of
  the new one (no state, warnings or errors carry over) except the run's
  display state (theme, mouse, watch, sidebar width/visibility, metadata,
  line numbers, margins). A vault that cannot open leaves the open one
  untouched.

## Scrollbars

A scrollable pane draws a one-column bar only while its content overflows.
The thumb is proportional to the visible fraction of the text viewport and
its ends are flush with the track's ends at top and bottom. A press or drag
on a bar is a position control (note, table, help popup) or moves the
selection (list panels); it never opens a row, never moves keyboard focus,
and the release ending a drag is not a click.

## Keybindings (v1)

The **main view's** key set; the help popup must list every key here
(pinned by `doc_sync.rs`). Leaf's `/` search, TOC and history were not
vendored; the quick jumper was written for frond.

| Key | Action |
|---|---|
| `j` / `k`, ↑ / ↓ | Scroll (content); move selection (sidebar, backlinks) |
| PgUp / PgDn | Half page (content pane) |
| `g` / `G`, Home / End | Top / bottom (content pane) |
| Mouse wheel | Scroll the content pane; over the tree, the tag view, the backlinks panel, the search popup or the quick jumper it moves that pane's selection instead; over the outline it scrolls the panel's view |
| Press / drag on the note pane's scrollbar | Jump the note to that position; a drag follows the pointer until the button is released |
| Press / drag on a list panel's scrollbar | Move that panel's selection to that position; a drag follows the pointer until the button is released |
| Press / drag on the `.base` table's scrollbar | Jump the table to that row of its content; a drag follows the pointer until the button is released |
| Press / drag on the help popup's scrollbar | Jump the popup's body to that row; a drag follows the pointer until the button is released |
| Hover over a link (note pane) | Highlights the link in the theme's `link_hover` colour; the link focus does not move |
| `n` / `N` (note pane) | Move to the next / previous occurrence of the last search in the open note |
| Click (sidebar / content / backlinks / popup) | Moves keyboard focus to the clicked pane, then acts on the click; clicking a note opens it and moves focus to the content pane; a click on a row of the search or quick-jumper popup selects it (a second click on the selected row opens it), while the disambiguation popup takes no clicks at all; a click on a popup's chrome — its borders, the quick jumper's prompt, its footer — does nothing |
| `Tab` | Hide/show sidebar |
| `t` | Sidebar mode: tree ⇄ tags |
| `o` | Sidebar mode: the open note's headings (the outline); `o` again returns to the tree |
| `<` / `>` | Narrow / widen the sidebar (2-column steps, clamped) |
| `f` | Move the keyboard focus to the next pane: sidebar → note → backlinks → sidebar; a hidden sidebar or a closed backlinks panel is skipped |
| `h` / `l` (or ← / →) | Sidebar tree and tag view only: `h` collapses a folder (on a note row, its parent), `l` expands a folder; anywhere else they do nothing — they never move the focus |
| `Space` | Sidebar tree and tag view: expand / collapse the selected folder (on a note row, nothing) |
| `x` / `X` | Focus next/previous link **or checkbox** (document order) |
| `m` | Show / hide the note's frontmatter metadata block |
| `M` | Toggle mouse capture (off = the terminal selects text natively) |
| `Enter` / click | Open focused link; Enter/click on a checkbox toggles it |
| `Backspace` / `Ctrl+O` | Back / forward in the navigation stack (scroll restored) |
| `b` | Toggle backlinks panel (opening moves the focus into it) |
| `s` | Global vault search (Enter opens the hit line) |
| `Ctrl+K` | Quick jumper: fuzzy jump to a note by name (Enter opens it) |
| `v` | Vault picker: switch to another `[vaults]` entry (see "Vault picker") |
| `u` | Sync status refresh (also auto on watch events) |
| `]` / `[`, `1`–`9` | While a `.base` file is open: next / previous table view (wrapping), or view N |
| `w` | Toggle watch mode (content pane) |
| `Shift+T` | Cycle theme within the current group: presets, built-ins, then custom themes (session-only) |
| `Ctrl+T` | Theme group for `Shift+T`: all → light → dark → all. Changes the group only; the status line shows the group and its size (session-only) |
| `?` | Help popup: a centered single column with grouped sections (bold headers, keys aligned to one column) over a dimmed background, with a fixed title/footer; `j`/`k`/arrows, PgUp/PgDn, `g`/`G` scroll it; any other key closes it. The blank line between the groups is dropped when the body does not fit — then it scrolls behind a scrollbar |
| `q` / `Ctrl+C` | Quit (while the help popup is open, `Ctrl+C` closes the popup instead) |

The modal popups take their own keys instead of the app's; `Ctrl+C` quits
from any of them (closes the help popup).

- **Search (`s`)** — a query line over the vault's hits. In the query
  line, `Enter` runs the search, `Backspace` edits the query and `Esc`
  closes. In the results list, `j`/`k` (or the arrows) and PgUp/PgDn move
  the selection, `Enter` opens the selected hit's line, and any typed
  character returns to the query and refines it. `Esc` closes; `Ctrl+C`
  quits.
  The query is a **regular expression** when it starts with `re:`; the
  prefix is stripped and the rest is matched as a regular expression,
  case-insensitively, line by line. A query without the prefix is the
  case-insensitive substring search. An invalid regular expression is
  reported in the popup (the footer says what is wrong); nothing is
  searched and the popup stays in the query line with the query intact.
  The matches are highlighted in the results exactly as the substring
  matches are. An empty pattern (a bare `re:`) searches nothing: the
  popup shows its results list with no matches.
  The last executed search stays as the **active search**. In the note
  pane `n` moves to the next occurrence of the active search in the open
  note and `N` to the previous one, scrolling the occurrence into view;
  the search wraps around at both ends. The occurrences are the ones the
  search itself finds — in the note's source text, not in the rendered
  text — so a query finds the same places in the note as in the vault.
  With no active search, or with a note that has no occurrence, `n` and
  `N` do nothing.
- **Quick jumper (`Ctrl+K`)** — a query line over the vault's notes:
  `Enter` opens the selected note, `Backspace` edits the query, `j`/`k`
  (or the arrows) and PgUp/PgDn move the selection, any typed character
  goes into the query, and `Esc` closes (`Ctrl+C` quits). See "Quick
  jumper" below for the matching rules.
- **Disambiguation popup** (an ambiguous wikilink) — `j`/`k` or the
  arrows choose a candidate, `Enter` opens it, and any other key cancels
  the popup (`Ctrl+C` quits).

## Themes & configuration

- **Theme = `MarkdownTheme` + `UiTheme`** (chrome: sidebar, status bar,
  popups). `UiTheme`'s `[ui]` key list (app vocabulary, also what custom
  files accept): `sidebar_bg`, `sidebar_border_focused`,
  `sidebar_border_unfocused`, `selection_bg`, `changed_marker_fg`,
  `dimmed_fg`, `content_bg`, `status_bg`, `status_watch_on_fg`,
  `status_watch_off_fg`, `status_success_fg`, `status_dirty_fg`,
  `status_ahead_fg`, `status_behind_fg`, `status_error_fg`,
  `popup_border_fg`, `popup_dimmed_fg`, `popup_match_fg`,
  `popup_match_bg`, `scrollbar_hover_fg` — the sidebar (and backlinks
  panel) paint `sidebar_bg`, the status bar paints `status_bg`, popups
  paint `content_bg`, and a scrollbar's thumb paints `scrollbar_hover_fg`
  while the mouse is over it; see `docs/COLORS.md` for roles and sources.
  Four paired
  presets (arctic/forest/ocean/solarized) reuse leaf's
  preset values; **14 built-in themes** (catppuccin-latte/frappé/macchiato/
  mocha, dracula, dracula-alucard, gruvbox, nord, rose-pine,
  rose-pine-dawn, rose-pine-moon, tokyonight-day/night/storm) are compiled
  into the binary (ported from the user's leaf theme files, `[ui]` keys
  translated to the app vocabulary at port time). Custom theme files
  (TOML: `base` + `appearance` + `syntax` + `[ui]` + `[markdown]`) load
  with preset inheritance — `[markdown]` field names are the engine's own;
  `[ui]` uses
  the app's own vocabulary (`sidebar_*`, `status_*`, `popup_*`) ONLY —
  leaf's `[ui]` key names are not accepted in custom files (they warn as
  unknown). Unknown `[ui]`/`[diff]`/`[markdown]` keys are ignored with a
  listed warning (never silently). `[diff]` has no diff view. An unknown
  `base` preset is a hard load error (the file is skipped and named), and
  so is a missing or invalid `appearance`.
- **The selected row** of every list panel (the sidebar tree, the outline,
  the tag view, the backlinks panel, and the search, quick-jump and
  disambiguation popups) is one full-width bar: its background is
  `selection_bg` across the panel's whole inner width (up to the scrollbar
  column when one is drawn), and its text is painted in the panel's own
  background colour (`sidebar_bg` for the sidebar family, `content_bg` for
  the popups). This is the app's inverse-video rule, the same one the link
  focus highlight uses (`crates/app/src/links.rs`): the selection background
  and the row's text colour are never the same colour, so the selected row
  stays legible in every theme. The selected row's own colours are dropped:
  the status glyph, the changed marker and the dimmed name keep their shape,
  not their colour. A search or quick-jump match highlight inside the
  selected row is kept as it is.
- **Theme dirs:** `~/.config/frond/themes/` (frond-format TOML files only; the
  leaf compat directory is no longer read). `FROND_THEMES` overrides the
  directory (tests and smokes only).
- **Appearance:** every theme is light or dark. Presets and built-ins declare
  it in code; a custom file must set `appearance = "light"` or `"dark"`, and
  a file without a valid value is skipped with a load error. The rotation
  groups (`Shift+T` / `Ctrl+T`) filter on it. Details in `docs/COLORS.md`.
- **Resolution:** `--theme` flag > `FROND_THEME` env > config.toml `theme` key >
  default (`ocean`). A name resolves as a preset, then a built-in, then a
  discovered custom file. A custom file whose name matches a preset or
  built-in is never loaded — the reserved name wins and a warning says so
  (never silently). An unknown theme warns and falls back to the
  default; a custom theme's unknown `syntax` name falls back to the default
  syntect theme with a warning.
- **Config `~/.config/frond/config.toml`:** `theme`, `vault` (a path,
  or a `[vaults]` name), `vaults` (a table of `name = "path"`, `~`
  expanded: the vault picker's entries), `watch`
  (bool, default on: the *open note* re-renders when the file changes —
  the vault-wide scan behind the sidebar and the index always runs),
  `mouse` (bool, default on; off = native text selection),
  `sidebar_width` (columns, clamped 24–120), `metadata` (bool, default
  on; off = the note's frontmatter block does not render),
  `theme_rotation` (`all` | `light` | `dark`, default `all`: the group
  `Shift+T` starts in), `margin` (blank columns on each side of the note,
  0–10, default 2), `margin_y` (blank rows above and below the note, 0–5,
  default 1), `icons` (`nerd` | `unicode`, default `nerd`: the note
  and base icons on the status bar; `nerd` needs a Nerd Font in the terminal),
  `line_numbers` (bool, default off: the note pane shows a gutter with the
  note's source line numbers).
  Read at
  startup; `--vault`/`--theme`/`--watch`/`--mouse` override. Missing file =
  defaults; malformed file = warning + defaults (never a crash); unknown
  keys are ignored *with a warning* (never silently).
  `frond --config-show` prints a commented template of every key.
- **Live:** `Shift+T` cycles presets, built-ins, and discovered custom
  themes with an instant re-render, filtered by the current rotation group
  (session-only, never persists). The
  config file's mtime is polled on the 1 s watcher tick; a changed `theme`
  key live-applies. `vault` and `vaults` changes apply on the next launch; `watch`
  stays the `w`-key session toggle.
- **Unreadable directories and files:** a path the scan (startup or later)
  or the open-note poll cannot read is reported on the status bar, because
  a skipped note is one the reader cannot find, so it is never silent. It is
  a background fact: it lasts as long as the condition, clears itself, is
  reported once, and never hides a newer error the user still needs. Known
  gap: a `.base` file's permission break goes unreported.

## Status bar

- Segment order: name, size, scroll %, watch, render clock, `mouse off`,
  `metadata off`, git, then a message.
- The scroll % is a fixed four-column field, so the segments after it never
  shift under the pointer while scrolling. It describes the content pane
  whatever has the focus.
- The frontmatter status is **not** on the bar (the sidebar shows it), and
  the full path is never shown; clicking the name copies the vault-relative
  path (OSC 52).
- Message precedence: a real error, then `.base` warnings, then the walk
  warning, then info messages (3 s). Hints show only when they fit whole
  and no message is shown.

## Quick jumper (`Ctrl+K`)

Matches note *paths* (the search `s` matches *content*). Case-insensitive
subsequence match, live on every keystroke; a match inside the file name
beats one in the folder. Modal: typed characters never reach the app.
Opening goes through the navigation stack.

## Outline (`o`)

- The open note's headings, numbered as leaf does. Empty while a `.base`
  table is open (the hidden note's headings would be stale).
- The **active** heading (last at or above the viewport top) and the
  **selection** (the reader's cursor) are different things. A note scroll
  takes the selection with it; a jump pins the heading until the reader
  scrolls the note again. The wheel over the outline scrolls the panel's
  view, not its cursor (leaf's rule); other lists' wheels move selection.
- A new note resets both to its top and drops the pin.

## Guarded writes

The app's one write feature: clicking a rendered checkbox glyph (or
`Enter` on a focused one) cycles the marker `- [ ]` → `- [~]` → `- [x]` →
`- [ ]`. The write is guarded on every attempt; any failed guard is a
status-bar error, never a dialog and never a partial write:

1. on-disk mtime+size must match what was parsed (no racing external edit);
2. the repository that directly contains the note must be clean and the
   branch neither ahead nor behind (syncing is the user's job; an
   unreadable git status refuses too). The guard follows the note's own
   repo — `repo_toplevel` is resolved from the note's directory, so a
   note inside a nested repository is guarded by that nested repo, not
   the vault root's. A note not inside any repository skips the git
   guard but keeps the mtime guard;
3. the write itself re-scans the exact source line and refuses on a
   marker-state mismatch.

The write is byte-preserving outside two edits: the marker state byte on
that one source line (located by re-scanning the line, immune to
wikilink-preprocessing offset shifts) and the frontmatter `updated:`
value (bumped to today, only when the field already exists — an absent
field is never added; the key, post-colon whitespace, any trailing
comment, and the line terminator including a CRLF's `\r` are preserved).
The frontmatter block is recognized with the reader's own fence rules: a
CRLF `---` fence counts, and the field is only bumped inside the block,
never in the body.
Replacement is atomic: the original's permissions are read together with
the content (before the temp file exists — unreadable metadata refuses
the write), the temp file is fsynced before the rename, and the existing
watch/reload + reindex pipeline picks the change up on the next poll.

## `.base` table views

Opening a `.base` file shows its `type: table` views (`]`/`[`, `1`–`9`),
with `sort`, `groupBy` and clickable `file.name`/`file.asLink` cells.
Filters (`crates/vault/src/base.rs`, no YAML dependency): nested `and`/`or`
of `file.inFolder`, `file.hasTag`, `==`, `!=`, and one
`prop >= today() - "Nd"` date form. `!=` is an approved extension beyond
Obsidian's Bases surface: a real base needs it, and failing open without
it would wrongly include rows.

**Fail-open contract:** anything not understood (an unknown filter,
malformed quoting, nesting over 32, tab indentation, an unknown view type,
an unparsable file) widens the visible set with a warning, never narrows
it silently. Unsupported formulas render an em-dash.

`.base` files are not index entries; the table re-derives from the live
index on every reindex, so note edits move rows through the normal watch.
