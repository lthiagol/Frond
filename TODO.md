# frond — the work in front of us

The project's state: what is in flight, what is open, and the order. It is
**tracked**, so it travels with the repository.

**What is done is done.** The changelog says what shipped and the git log
says how; neither is copied here. A list that is kept up to date is a list
that goes stale, and this project's own history is a run of stale lists
(the header's height, the open work, the carried lows). One fact, one
home:

| what | where it lives |
|---|---|
| the rules the work follows | `AGENTS.md` |
| what the app does | `SPEC.md` |
| what shipped | `CHANGELOG.md`, and the git log |
| what is in flight, what is open, the order | this file |

## How to resume

Read `AGENTS.md`, then this file. The work in flight is under **In
flight**; the open work is under **Open**, with the order under **Next**.

The flow's own rules are what made the last cycle work — keep them: one
unit at a time, a fresh builder and fresh reviewers per unit, the gate run
by the orchestrator and never taken on trust, and the release notes
covering every user-visible change.

## In flight

Nothing. The tests run on the sample vault (`testvault/`, map and the
which-tests-use-it rule in `docs/TESTVAULT.md`): every smoke suite and the
whole-vault Rust tests. `## [Unreleased]` is empty — the change is
test-only.

## Open

Nothing.

## Next

1. The human's requests.
