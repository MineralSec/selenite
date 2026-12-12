# Handoff: where Phase C stands and how to pick it up

_Last updated: 2026-12-09, after C10 and the maintainer's hands-on test: Phase C is feature-complete; fixes for what the test found are under way (see "Findings from the maintainer's hands-on test"). Read this first, then `docs/status.md`, `docs/plan-phase-c.md` and the end of `DECISIONS.md`._

## State

- **Branch `main`.** C10 is the latest milestone; check `git log` and the latest CI run before going on.
- **The working tree is clean.**
- **Phase C progress,** in the adopted order C1 → C4 → C2 → C3 → C6 → C7 → C5 → C9 → C8 → C10:

| Milestone | State | Decision | Main code |
|---|---|---|---|
| C1a/b/c: decisions, four agents, latency | done | #138–#140 | `crates/hooks/src/{lib,claude,agents}.rs`, `crates/cli/src/install.rs`, `crates/cli/examples/bench_hook.rs` |
| C4a: self-protection | done | #141 | `crates/core/src/guard.rs`, `crates/hooks/src/protect.rs` |
| C4b: hook integrity, watcher, enforcement gaps | done | #142 | `crates/cli/src/integrity.rs`, `crates/store/src/gaps.rs` |
| C2: provenance | done | #143 | `crates/core/src/context.rs`, `crates/hooks/src/context.rs`, `crates/store/src/context.rs` |
| C3a: approvals (`up` + `helmlock approve`) | done | #144 | `crates/core/src/approval.rs`, `crates/hooks/src/approval.rs`, `crates/cli/src/approve.rs` |
| C3b: Approvals page, notifications, inferred native answers, `ask_via` | done | #145 | `crates/server/src/approvals.rs`, `web/src/pages/ApprovalsPage.tsx`, `crates/cli/src/notify.rs` |
| C6: simulator and presets | done | #146 | `crates/core/rules/presets.toml`, `crates/store/src/simulate.rs`, `crates/cli/src/simulate.rs`, `web/src/pages/WhatIf.tsx` |
| C7a: SIEM framework | done | #147 | `crates/core/src/siem.rs`, `crates/store/src/siem.rs`, `crates/cli/src/sinks.rs` |
| C7b: SIEM destinations | done | #148 | `crates/cli/src/sinks.rs`, `crates/cli/src/syslog.rs`, `content/sentinel/` |
| C7c: Sigma detection pack | done | #149 | `content/`, `crates/core/tests/sigma.rs` |
| C5: install and coverage, Copilot CLI | done | #150 | `crates/cli/src/{install,discover}.rs`, `crates/hooks/src/coverage.rs` |
| C9: evidence, canaries, AARM | done | #151 | `crates/store/src/evidence.rs`, `crates/verify/`, `crates/core/src/canary.rs`, `docs/aarm.md` |
| C8a: signed team policy, exemptions, anchoring | done | #152 | `crates/core/src/org_policy.rs`, `crates/store/src/{org.rs,team/policy.rs,sync.rs}`, `docs/team-policy.md` |
| C8b part 1: team approvals | done | #153 | `crates/store/src/team/approvals.rs`, `crates/core/src/approval.rs` (`TeamAnswer`), `crates/cli/src/login.rs` (`team_approvals_once`), `web/src/pages/TeamApprovalsPage.tsx` |
| C8b part 2: managed install (MDM) | done | #154 | `crates/cli/src/managed.rs`, `crates/store/src/managed.rs`, `docs/managed-install.md`, `docs/mdm/` |
| C10: Phase C definition-of-done check | done | #155 | `docs/phase-c-dod.md` |

User docs for what's built: `docs/enforcement.md`, `self-protection.md`, `bypass-catalog.md`, `provenance.md`, `approvals.md`.

## Next

**Detection v2** (`docs/plan-detection-v2.md`, DECISIONS #175): D0 is done; continue with D1 (the secrets engine).

Phase C is done. What remains is listed in `docs/phase-c-dod.md` → "Still open" and in `docs/MAINTAINER_TODO.md`: the maintainer's real-agent captures (`helmlock hook-fields`), one run per real SIEM, pinning the pySigma tools, managed paths on real machines, and the release. Act on what they report; anything new beyond Phase C needs a plan the maintainer approves.

C8 building blocks to reuse: `Control::policy_signing_key` (seal a per-org key the same way for the approval-answer key), `upgrade_once` in `crates/store/src/pg.rs` (additive org tables go in `migrations-pg/0003_anchoring.sql` or a new `IF NOT EXISTS` file), `device_of` in `crates/server/src/team.rs` (device bearer auth), and `fetch_policy_key` in `crates/cli/src/login.rs` (pin at login).

## Findings from the maintainer's hands-on test (2026-12-09)

The maintainer installed helmlock into their own Claude Code on macOS and tried self-protection, block and ask by hand. Being fixed on the branch `fix/phase-c-test-findings`, one commit each, most severe first (DECISIONS #173 onwards):

| # | Finding | State |
|---|---|---|
| 1 | An `ask` rule added after install let the action run unasked: Claude Code killed the hook at its 5 s timeout mid-wait and allowed the call | **Fixed** (#162) |
| 2 | Nothing shows that an approval is waiting outside the Approvals page (no sidebar badge, tab title or banner); the desktop notification doesn't arrive every time | **Fixed** (#169) |
| 3 | The UI doesn't show helmlock's decisions: blocked and asked calls look like ordinary tool errors, with no receipt or reason, and integrity events (such as a pause) aren't shown | **Fixed** locally (#168, #170); the team server doesn't serve them yet |
| 4 | Self-protection misses a binary name built from variables in the same command (`G=glass; B=box; …/${G}${B} pause`); documented as missed, but this simple form can be resolved | **Fixed** (#163) |
| 5 | The data directory was created world-readable (755) before `helmlock up` first ran, and `doctor` reports both FAIL and ok for it | **Fixed** (#164) |
| 6 | `helmlock policy test --read <private key path>` is blocked by `secret-read.ssh`, though it never reads the file | **Fixed** (#165) |
| 7 | `Cargo.lock` pins yanked crates: `serde` 1.0.229, `sha2` 0.11.2, `pin-project-lite` 0.2.18 | **Fixed** (#166) |
| 8 | CI on `main` is red: the macOS hook-latency gate (p99 64.8 ms over 60 ms on a shared runner) and the Playwright search test | **Fixed**: latency gate (#167), Playwright search test (#172; to be confirmed by CI's end-to-end job) |
| 9 | Found while fixing the others with the hooks installed: the shell lexer reads heredoc bodies as words, so a heredoc mentioning helmlock next to a glob character is blocked by self-protection (a false block) | Open (#171) |

Confirmed working in the same test:
- self-protection against reading the data directory, `helmlock pause`, shell writes to agent settings, and `bash -c`/`env` wrappers;
- `block` on SSH key reads through `cat`, the Read tool and `sh -c`, without false positives on `known_hosts`, `config` and `*.pub`;
- approve, deny, a remembered denial, and a late approval used once as a grant.

## Waiting on the maintainer

- **`helmlock hook-fields --agent codex|cursor|gemini-cli`** output, to confirm the payload formats. It shows field names only, never values. The parsers to adjust are `codex_action`, `cursor_action` and `gemini_action` in `crates/hooks/src/agents.rs`; context folding for those agents reads `tool_response`, `tool_output`, `output` and `result`.
- **One manual run per real SIEM,** in C7b.
- **The repository moves to `github.com/helmlock/helmlock`** once the maintainer transfers it (`docs/MAINTAINER_TODO.md`). The code and docs already use the new URL. Leave this clone's `origin` alone until the maintainer says the transfer is done.

## Working rules (from `CLAUDE.md` and the maintainer)

- **Toolchain commands run only in the dev container.** Check `HELMLOCK_IN_CONTAINER=1` (or, in a container built before a rename, `GLASSBOX_IN_CONTAINER=1` or `BLACKBOX_IN_CONTAINER=1`).
- **Before every commit and push,** read `docs/PUBLIC_REPO_SAFETY.md`. Commit with `TZ=UTC` and the noreply identity `momo774 <momo774@users.noreply.github.com>`. The hooks must report `public-safety: clean`; never bypass them.
- **Never commit real data,** or anything from `/host-claude`. Fixtures are synthetic. Secret-shaped test values are built with `concat!` so the scanner never sees a literal.
- **Each milestone ends with** fmt, clippy (`-D warnings`), `cargo test --workspace`, `pnpm -C web lint && typecheck && test`, then README, CHANGELOG, status, plan, a DECISIONS entry (append-only), and a commit. Push when green. Let the pushed CI go green on all three OSes before the next push.
- **Never** publish packages, push tags or create releases.

## Gotchas learned the hard way

- **Perl substitutions:** never use `|` as the delimiter when the pattern contains `\|`, because it turns into alternation and inserts text at the start of the file. Use `/` or `#` as the delimiter, or the Edit tool. `s{...}{...}` breaks on unbalanced braces in Rust code.
- **The sandbox's `TMPDIR`** differs from CI's. Write tests that don't depend on temp-path shape.
- **Windows:**
  - An unquoted path with backslashes in a POSIX command gets its backslashes eaten, by bash and by the guard alike. Quote paths in tests.
  - `try_lock` needs read access on Windows. The spool append spun 2 s per call until that was fixed.
  - Hard links may be unsupported: key creation falls back to a rename.
- **The bench needs `--bins --examples`,** or it measures a stale binary.
- **`cargo fmt` after any path or text rewrite in tests:** CI fails `fmt --check` on lines that grew.
- **A new `Receipt` variant breaks exhaustive matches** in `crates/hooks/tests/claude.rs`. Use `_ =>`.
- **Adding a field to `RiskInput` or `Observation`** means updating every literal: grep for `inventory_changes:` or `receipts:` respectively.
- **Org-schema tables need `upgrade_once`.** Org schemas have no numbered migration runner: additive tables use `CREATE TABLE IF NOT EXISTS` in `crates/store/migrations-pg/0003_anchoring.sql`, applied on org creation and on first `PgDb::connect` per process. Grant `SELECT` to the org role there too.
- **Perl `$1[`** in a replacement is read as an array element. Write `${1}`.
- **No `python3`** in the container. Use perl or the Edit tool.
