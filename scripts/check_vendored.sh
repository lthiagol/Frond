#!/bin/sh
# The vendored engine's boundary (AGENTS.md; crates/engine/VENDORED.md):
# a change under crates/engine/src must record itself in VENDORED.md in the
# same diff. Usage: scripts/check_vendored.sh [<base-ref>]  (default: origin/main)
set -eu
base="${1:-origin/main}"
changed=$(git diff --name-only "$base"...HEAD)
if printf '%s\n' "$changed" | grep -q '^crates/engine/src/' &&
    ! printf '%s\n' "$changed" | grep -qx 'crates/engine/VENDORED.md'; then
    echo "crates/engine/src changed without crates/engine/VENDORED.md:" >&2
    printf '%s\n' "$changed" | grep '^crates/engine/src/' >&2
    echo "Record the deviation in VENDORED.md, or leave the vendored engine alone." >&2
    exit 1
fi
