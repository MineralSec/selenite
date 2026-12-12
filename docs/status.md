# Status and handoff

_Last updated: 2026-12-09: **Phase C is feature-complete. C1a (decisions before the action in Claude Code, DECISIONS #138) is done; C1b (Codex CLI, Cursor, Gemini CLI, `helmlock install`, DECISIONS #139) is done in code, with the formats to be confirmed by the maintainer via `helmlock hook-fields`. C1c (latency, DECISIONS #140) is done on Linux, with macOS and Windows measured in CI. C4 (self-protection, DECISIONS #141 and #142) is done: the guard (C4a), and hook integrity in `doctor`, the settings watcher and enforcement gaps (C4b). C2 (provenance, DECISIONS #143) is done: the hero rule blocks a secret sent after a prompt injection, and tampering with a session's history is detected. C3 (informed approvals, DECISIONS #144 and #145) is done: helmlock asks through the Approvals page, notifications and `helmlock approve` when the agent can't. C6 (simulator and presets, DECISIONS #146) is done. C7 (SIEM framework, destinations and the Sigma content pack, DECISIONS #147 to #149) is done. C5 (install and coverage, Copilot CLI, DECISIONS #150) is done. C9 (evidence bundles, canaries, AARM self-assessment, DECISIONS #151) is done. C8a (signed team policy, exemptions, receipt sync and checkpoint anchoring, DECISIONS #152) is done. C8b (team approvals, DECISIONS #153; managed install for MDM, DECISIONS #154) is done. C10 (DECISIONS #155) is done: Phase C is feature-complete, checked in `docs/phase-c-dod.md`. What remains is the maintainer's (real-agent captures, real SIEM runs, managed paths on real machines, release).**_

**Hands-on test (2026-12-09):** the maintainer tried enforcement in their own Claude Code. Eight findings; #1 (an `ask` could run unasked) is fixed on the branch `fix/phase-c-test-findings` (DECISIONS #173). The list and their state are in `docs/handoff.md`.

Read `CLAUDE.md`, then `docs/plan.md`, then `DECISIONS.md`, then this file. For Phase C, start with the next section.

## UI redesign (merged 2026-12-09)

- **Merged** into `main` after Phase C (C10). The team Approvals page (C8b) was added to the new sidebar for owners and admins.
- **What changed:** a grouped left sidebar; the home screen as a security overview (status line, severity counts, top findings); Findings at `/findings` (`/risks` redirects); Sessions, Files, Search and Tools on the same page header, table and form controls. Two maintainer reviews in the browser were addressed. Approvals (C3b) is in the sidebar, and the policy simulator (C6) is on Findings when a rule is selected. DECISIONS #156–#161 have the details (numbered #153–#158 on the branch).
- **The one API change:** `GET /api/v1/files` returns `risk_max` (DECISIONS #159, `docs/api.md`). No migration.
- **Verified:** `pnpm -C web lint`, `typecheck` and `test` (67 tests); `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` and `cargo test --workspace`. Not run: the Playwright e2e (CI only).
- **Open:** a check in a real browser at several widths of the Sessions columns and the one-row Findings filters. Overview and Findings numbers only match when Findings has fewer than 1,000 matching findings (the feed cap); Findings says so when it is hit.

## Resume here: Phase C (state at end of 2026-12-07)

### Where things are

- **Phase C is in progress: C1a is done** (DECISIONS #138, `docs/enforcement.md`).
  - Policy decisions before the action work in Claude Code: rules can `observe` (default), `warn`, `guide`, `ask` or `block`. Receipts are chained in the ledger, with fail modes, last-known-good policy, `pause`/`resume` and `policy test`.
  - The plan (research, design, every recommended decision adopted, DECISIONS #137) is merged into `main`; the branch `docs/phase-c-plan` is no longer needed.
  - **C1b's code is done** (DECISIONS #139): the same decisions in Codex CLI, Cursor and Gemini CLI, `helmlock install` for all four, and caller identification.
    - **Still open:** confirming those three formats against the real agents. The maintainer runs `helmlock install`, uses each agent briefly, and shares the output of `helmlock hook-fields` (field names only, never values).
  - **C1c is done on Linux** (DECISIONS #140): hook p99 is 4.8 ms on the fast path and at most about 11 ms with every rule blocking. CI measures macOS and Windows.
  - **C4a is done** (DECISIONS #141): agents can't read helmlock's data, change policy or hooks, or run its state-changing commands, even while paused (`docs/self-protection.md`).
  - **C4b is done** (DECISIONS #142): `doctor` checks every agent's hooks (`--fix` reinstalls), `up` watches them and records `integrity.hook_removed`, and Claude Code tool calls that ran without reaching the hook are `integrity.enforcement_gap` findings. Every known technique is in `docs/bypass-catalog.md` with its outcome and test.
  - **Found on the way:** the spool append spun until its deadline on Windows (about 2 s per hook call); fixed in its own commit.
  - **C2 is done** (DECISIONS #143): session context (`core::context`, folded by the hook in `crates/hooks/src/context.rs` and by the importer in `crates/store/src/context.rs`), `[rule.context]` conditions, pre-execution secret references, `secret-destinations.toml`, the hero rule `exfil.secret-after-injection` and a sixth demo session (`docs/provenance.md`).
  - **C3a is done** (DECISIONS #144): `crates/core/src/approval.rs` (requests, answers, action keys), `crates/hooks/src/approval.rs` (the flow, files, heartbeat), `crates/cli/src/approve.rs`; tests in `crates/hooks/tests/approvals.rs` (`docs/approvals.md`).
  - **C3b is done** (DECISIONS #145): the Approvals page (`web/src/pages/ApprovalsPage.tsx`, `crates/server/src/approvals.rs`), notifications (`crates/cli/src/notify.rs`), inferred native answers, `ask_via`.
  - **C6 is done** (DECISIONS #146): presets (`crates/core/rules/presets.toml`), `policy simulate|preset|set` (`crates/cli/src/simulate.rs`, `crates/store/src/simulate.rs`), the "what if" panel (`web/src/pages/WhatIf.tsx`).
  - **C7a is done** (DECISIONS #147): `crates/core/src/siem.rs` (event, encoders), `crates/store/src/siem.rs` (rows to events), `crates/cli/src/sinks.rs` (config, dispatcher, transports, mock-receiver tests); `docs/siem.md`.
  - **C7b is done** (DECISIONS #148): Splunk HEC, Elastic, Datadog, Sentinel (with `content/sentinel/helmlock-dcr.json`) and syslog/CEF (`crates/cli/src/syslog.rs`).
  - **C7c is done** (DECISIONS #149): `content/` (Sigma rules, fixtures, pipelines, dashboard, hunting queries), checked by `crates/core/tests/sigma.rs`.
  - **C5 is done** (DECISIONS #150): Copilot CLI, `uninstall --restore-backup`, `coverage` (`crates/hooks/src/coverage.rs`, `docs/enforcement-coverage.md`), `discover` (`crates/cli/src/discover.rs`).
  - **C9 is done** (DECISIONS #151): `crates/store/src/evidence.rs`, `crates/verify/` (lib, CLI, `verify.html`), `crates/core/src/canary.rs`, `docs/evidence-format.md`, `docs/aarm.md`.
  - **C8a is done** (DECISIONS #152): `crates/core/src/org_policy.rs`, `RuleSet::load_layers`, `crates/store/src/org.rs`, `crates/store/src/team/policy.rs`, sync receipts and anchoring in `crates/store/src/sync.rs`, `docs/team-policy.md`.
  - **C8b part 1 is done** (DECISIONS #153): team approvals (`crates/store/src/team/approvals.rs`, `TeamAnswer` in `crates/core/src/approval.rs`, `team_approvals_once` in `crates/cli/src/login.rs`, `web/src/pages/TeamApprovalsPage.tsx`).
  - **C8b part 2 is done** (DECISIONS #154): `crates/cli/src/managed.rs`, `crates/store/src/managed.rs`, `docs/managed-install.md`, `docs/mdm/`.
  - **C10 is done** (DECISIONS #155): `docs/phase-c-dod.md`.
  - **Detection v2 is planned** (DECISIONS #175, `docs/plan-detection-v2.md`). D0 is done (MITRE ATLAS in the controls catalog); D1, the secrets engine, is next.
  - **Next:** whatever the maintainer reports from the open checks in `docs/phase-c-dod.md` → "Still open". Fix anything `hook-fields` shows as different when the maintainer reports.
- **V1 Phases A and B are done** (see "Earlier handoff" below). Nothing in Phase C changes them yet.
- **Read in this order:**
  1. `docs/plan-phase-c.md`, the design. Its last three sections ("Milestones", "Decisions (adopted 2026-12-07)", "What Phase C does not do") are the short version.
  2. `docs/research/phase-c.md`, the facts the design rests on, with a source for each, checked 2026-12-06.
  3. DECISIONS #124–#136, the design choices, then #137, which records the adopted answer to every open question.

### The plan in brief

- **Goal:** take helmlock from recording what an agent did to deciding what it may do.
  - Every rule gets a decision, `observe | warn | guide | ask | block`. The strictest wins, and every built-in rule starts at `observe`.
  - Rules can depend on what happened earlier in the session (provenance), for example "after a prompt injection, don't send a secret anywhere".
  - Approvals show the approver why the agent wants to act.
  - Self-protection means the agent can't switch helmlock off.
  - SIEM export comes with a tested Sigma detection content pack.
  - Everything stays local-first, with no telemetry, free and open source.
- **How:**
  - Policy runs inside the existing `helmlock hook` process, with no daemon. The target is p99 under 30 ms.
  - Every decision becomes a signed receipt in the ledger.
  - SIEM delivery runs later from a durable outbox, never inside the hook.
- **New code:**
  - modules `core::policy` and `core::guard`;
  - crates `helmlock-hooks` (`crates/hooks`), `helmlock-sinks` (`crates/sinks`) and `crates/verify`;
  - `content/` for the Sigma rules;
  - store migration `0010`.
- **Milestones, in the adopted order (D14).** The maintainer's first proposal and the reasons for the change are in the plan. S is about one session, M about two, L about three, roughly 35–40 sessions in all.

| Order | Milestone | Size | Status |
|---|---|---|---|
| 1 | C1a decision engine and Claude Code protocol, receipts, fail modes, `pause`, `policy test` | L | **done** (DECISIONS #138, `docs/enforcement.md`) |
| 2 | C1b Codex, Cursor and Gemini CLI protocols, caller identification, `install` for all four | L | **code done** (#139); confirming the formats against the real agents waits on the maintainer (`helmlock hook-fields`) |
| 3 | C1c hook latency benchmark and fast path | M | **done on Linux** (#140: p99 4.8 ms fast path, ≤11 ms all rules blocking); macOS and Windows numbers from the CI `bench` job |
| 4 | C4 self-protection | L | **Done** (#141 guard, edit simulation, unwrapping, path forms, `--data-dir`; #142 `doctor` integrity and `--fix`, settings watcher, enforcement gaps, bypass catalog) |
| 5 | C2 provenance (session context, named conditions) | M | **Done** (#143) |
| 6 | C3 informed approvals | L | **Done** (#144, #145) |
| 7 | C6 simulator and presets | M | **Done** (#146) |
| 8 | C7a SIEM framework (outbox, OCSF, S3, OTLP, webhook) | L | **Done** (#147) |
| 9 | C7b SIEM destinations (Splunk, Sentinel, Elastic, Datadog, syslog/CEF) | L | **Done** (#148) |
| 10 | C7c Sigma detection content pack | M | **Done** (#149) |
| 11 | C5 `uninstall`, generated coverage table, `discover`, Copilot CLI | L | **Done** (#150) |
| 12 | C9 evidence bundle, verifier, canaries, `docs/aarm.md` | M | **Done** (#151) |
| 13 | C8a signed team policy layers | L | **Done** (#152) |
| 14 | C8b team approvals, managed (MDM) install | L | **Done** (#153, #154) |
| 15 | C10 Phase C definition-of-done check | S | **Done** (#155) |

The "done when" for each milestone is in the plan's milestone table, and the Phase C definition of done follows it.

### Done

- **Step 1, research** (`docs/research/phase-c.md`):
  - hook capabilities of Claude Code, Codex CLI, Cursor and Gemini CLI, and of the candidates Windsurf, OpenCode, GitHub Copilot CLI and Devin CLI;
  - how other hook-based tools approach enforcement, approvals, self-protection and SIEM (no code taken from either);
  - AARM's components and conformance requirements;
  - the SIEM targets, OCSF and Sigma.
- **Step 2, design:** `docs/plan-phase-c.md` and DECISIONS #124–#136.
- **Step 3, summary:** the summary went to the maintainer with a recommended milestone order and a recommendation for every decision.
- **Plan finished:** the maintainer asked to finish the plan, commit it and push it. Every recommendation is adopted (DECISIONS #137), and the plan, this file, `docs/MAINTAINER_TODO.md` and the README say so.
- **Findings that matter outside Phase C:**
  - **Today's hook can mislabel other agents.** Devin CLI and Cursor, by default, run hooks from Claude Code's settings files, and Copilot CLI runs them from a repository's `.claude/` settings. So the `helmlock hook` that `setup claude-code` installs can receive those agents' payloads and record them as Claude Code. The fix (caller identification) is planned for C1b, DECISIONS #133.
  - **Agents are changing fast:**
    - Cursor's docs now redirect to "Grok Build" (xAI), and its terminal agent moved to a new `grok` CLI.
    - Windsurf's Cascade agent was removed; it is now Devin Desktop.
    - Gemini CLI's free tiers are moving to Antigravity CLI.

### What's left

1. **Done:** the plan is merged into `main`, and C1a is built and tested.
   - **Its done-when:** `crates/cli/tests/enforce.rs`, the real binary blocking `cat ~/.ssh/id_rsa` at `block`, allowing and flagging it at `observe`, with the decision in the ledger.
   - **Golden protocol tests:** `crates/hooks/tests/claude.rs`.
2. **Changing a decision is still possible.** Append a new DECISIONS entry before the milestone that depends on it starts. Don't edit #124–#138, because DECISIONS is append-only. Then update the plan to match.
3. **Every Phase C milestone is done (C10 checked it, `docs/phase-c-dod.md`); next is the maintainer's open checks.** It needs the dev container; check `HELMLOCK_IN_CONTAINER` first.
   - **Where C1b lives:** protocols in `crates/hooks/src/agents.rs`, the runtime in `run_for`, `install` in `crates/cli/src/install.rs`, and `hook-fields` in `crates/cli/src/policy.rs`.
   - **Its tests:** `crates/hooks/tests/agents.rs` (golden), and `crates/cli/tests/enforce.rs` (install, then the real binary as each agent's hook).
   - **When the maintainer shares `hook-fields` output:** adjust the parsers (`codex_action`, `cursor_action`, `gemini_action`) and add golden cases built from the reported field names, never from raw payloads.
   - **C1c (DECISIONS #140):** `crates/cli/examples/bench_hook.rs` and the CI `bench` job. All three OSes are in `docs/enforcement.md` (Windows p99 about 20 to 27 ms once the spool-lock fix landed).
   - **C4 (DECISIONS #141, #142):** the guard is `crates/core/src/guard.rs` and `crates/hooks/src/protect.rs`; integrity is `crates/cli/src/integrity.rs` (used by `doctor`, `install` and `up`); gaps are `crates/store/src/gaps.rs`. Deferred: Claude Code's `ConfigChange` hook (confirm its payload first), Gemini folder trust in `doctor`, and gaps for the other agents once `hook-fields` confirms their call ids.
4. **Then the remaining milestones**, in the order above. Each one ends with the usual `CLAUDE.md` workflow: checks, docs, README, this file, and a commit.
5. **Some steps need the maintainer** (accounts and services helmlock doesn't have):
   - in C1b, one session per agent (Codex, Cursor, Gemini CLI) to capture synthetic hook payloads, and later one for Copilot CLI in C5;
   - in C7b, one manual run against each real SIEM;
   - optionally, an IANA private enterprise number and the ASIM vendor registration (D15).
6. **Re-check fast-moving facts before building on them.** At the start of C1b, re-read the agents' docs and update the research doc's "checked" date. In particular:
   - Cursor's hook format under Grok Build, and the `grok` CLI;
   - Gemini CLI versus Antigravity CLI;
   - Codex's `onFailure` (0.173 and later) and whether it supports `ask` yet;
   - whether a project's `disableAllHooks` in Claude Code overrides user hooks (inferred from the docs, not stated);
   - the latest OCSF version (1.10.0 when this was written).
7. **A small fix, in its own commit:** `scripts/check-public-safety.sh` crashes under macOS's bash 3.2 when `.git/info/safety-patterns` is missing or empty (see "Gotchas").
8. **Older open items are unchanged:** the Phase A deferrals and the release. See "Earlier handoff" below and `docs/MAINTAINER_TODO.md`.

### Taking over on another machine

- Toolchain commands (cargo, pnpm, tests) run only in the dev container; check `HELMLOCK_IN_CONTAINER` first (`CLAUDE.md` rule 1). Docs-only work doesn't need the container, but every Phase C milestone does.
- Before the first commit in a new clone, follow `docs/PUBLIC_REPO_SAFETY.md`:
  - set the repo's noreply identity (see "Gotchas");
  - create `.git/info/safety-patterns`;
  - install the `pre-commit` and `pre-push` hooks.

## Earlier handoff: v0.1, Phase A and Phase B (last updated 2026-12-04)

**Where things are:**
- **v0.1 (M1–M9) and V1 Phase A (V0, A1–A10) are done, committed and pushed.** The version is **0.2.0** (not published). `CHANGELOG.md` has the release-notes draft.
- **Phase A, by milestone** (DECISIONS #92–#102):
  - V0: import speed;
  - A1: event model v2;
  - A2: verified control tags;
  - A3: security overview home screen;
  - A4: causal chains;
  - A5: prompt-injection detection;
  - A6: secret exposure tracking;
  - A7: MCP and tool inventory;
  - A8: Codex CLI, Gemini CLI and Cursor;
  - A9: OTLP receiver;
  - A10: hardening and release prep.
- **STOP HERE.** The maintainer asked to stop after A10. **Phase B (team server) must not start** until the maintainer:
  1. ~~decides the server license~~ done: Apache-2.0 (DECISIONS #104);
  2. ~~answers the open decisions~~ done (DECISIONS #104);
  3. ~~approves the threat model~~ done 2026-12-04. **Phase B complete:** B1a storage interfaces done (#105), B1b Postgres backend done (#107); B1c S3-compatible blobs done (#108); B2a team server accounts, roles, visibility and access log done (#109, `docs/team-server.md`); B2b encryption at rest done (#112); B2c retention done (#113); B3 `helmlock login` done (#114, #115); B4 sync done (#116, #117: redacted upload, per-device chain verification); B7 Docker image and compose done (#118); B5 part 1 team UI done (#119); B6 alerts and exports done (#120); B5 part 2 filters done (#121); B8 definition of done verified (#123, `docs/v1-dod.md`). **V1 Phase B is feature-complete;** what remains is listed under "Still open" in docs/v1-dod.md.
- **Deferred from Phase A** (small, can happen before or after the release):
  - `setup` for the Codex, Gemini CLI and Cursor hooks;
  - Codex token usage;
  - gRPC and compressed OTLP;
  - redacting session titles and paths.
- **Unverified here:** CI on all three OSes for the Phase A commits, the Playwright e2e (CI only; the landing page is now the overview), and the UI in a real browser.
- The working tree is clean. Every commit and push goes through `docs/PUBLIC_REPO_SAFETY.md` and the local hooks.

**Waiting on the user (agents: remind them; don't do these yourself):** the full, detailed list is in **`docs/MAINTAINER_TODO.md`** (keep it current). Short version:
1. **Before the next container rebuild:** copy `.devcontainer/local.env.example` to `.devcontainer/local.env` and set `HELMLOCK_HOST_CLAUDE_PROJECTS` to the Windows `.claude/projects` path (as WSL sees it). Otherwise `/host-claude` is empty after the rebuild.
2. **Rebuild the container** (it adds the GitHub CLI). Then run `gh auth login` in a container terminal with a fine-grained token limited to this repo (Actions: read, Pull requests: read and write). After that, agents can check CI and handle PRs.
3. **Close Dependabot PR #1** (`@types/node` 24 → 26): don't merge it (DECISIONS #59). The config now ignores those majors.
4. **Check that CI is green** after the latest pushes, especially the Windows ACL test fix (`cd0db04`) and M6.
5. Optional: allowlist `static.rust-lang.org`, so agents can compile-check Windows-only code locally.

**Decisions still open (defaults in brackets):**
- **Playwright:** decided, CI only (DECISIONS #74). Allowlisting the Playwright download hosts would let agents run it locally too.
- **Name:** `helmlock` since 2026-12-12: command, package and domain `helmlock.dev` (DECISIONS #173, `docs/RENAMING.md`). Moving the GitHub repository is up to the user.
- **VS Code marketplace/server hosts on the firewall allowlist:** [keep].
- **OWASP ids:** verified 2026-12-03 together with the SOC 2 mappings (V1 A2, DECISIONS #94).
- Remove the `lucide-react@1.84.0` release-age exemption once that version is more than 3 days old (DECISIONS #31).

**Known gaps and risks (not bugs, but don't lose track):**
- **Not yet verified:** the dev container rebuild with the new opt-in mount and firewall switch; Codespaces; and the UI in a real browser beyond the user's quick look. There are no Playwright tests yet.
- **Not yet confirmed:** that CI's `cargo deny` and `cargo audit` accept every dependency added since M2. They aren't installed locally.
- **Not reflected in the UI:** session titles, project paths and branch names aren't redacted, and the README says so.
- **Live mode:** a subagent's first events can stay unlinked if its `.meta.json` appears late.
- **Merging:** done in M8 (fill blanks, union sources).
- **Coverage gaps:** records newer than the latest checkpoint aren't covered by a signature, and the signing key is local. Both are documented.
- **Not done yet:** the performance benchmark (1 GB) and the fuzz targets (M9).
- **Data in the container** (`~/.local/share/helmlock`) is lost on rebuild.

**Remaining milestones:**


- **M9:** `demo`, packaged installers via cargo-dist (so anyone on any OS can install without Rust or pnpm), LICENSE/SECURITY/CONTRIBUTING, performance pass, fuzzing.


## Done

The repository uses **SHA-256 object ids** (to match the GitHub repo), and its unpushed history was rewritten on 2026-12-02 to remove personal details. Ids are short SHA-256 prefixes; they change whenever history is rewritten.

| Commit | What |
|---|---|
| `dde9359` | Repo init: `.gitignore`, `.gitattributes` (LF everywhere, needed for stable hashes and snapshots), DECISIONS.md |
| `f5b567d` | **M1**: workspace, event model, store schema and migrations, CLI skeleton, web scaffold, CI, deny.toml, docs/event-schema.md |
| `2a81cee` | Dev container, pnpm conversion, SHA-pinned CI, cargo-audit, Dependabot, CLAUDE.md, docs/dev-environment.md |
| `bf9f612` | Handoff docs for the move into the container |
| `f2ffc7a` | pnpm lockfile + `lucide-react` release-age exemption (DECISIONS #31) |
| `9a546fb` | Dev container made portable: opt-in host transcripts, Codespaces-aware firewall (DECISIONS #32) |
| `4605fff` | **M2**: Claude Code transcript adapter, incremental import, watcher, `import`/`up` (DECISIONS #33–43) |
| `87dcfe2` | **M3**: local read API, auth and guards, embedded UI, `up` serves (DECISIONS #44–48, `docs/api.md`) |
| `9c55f33` | **M4**: sessions list and session replay UI (DECISIONS #49–52) |
| `32c9b67` | Public-repo safety: checklist, scanner, hooks (CLAUDE.md rule 6) |
| `340ccf4` | **M5**: tamper-evident ledger, signed checkpoints, `helmlock verify` (DECISIONS #53–57) |
| `49078d0`, `cd0db04`, `9a26661` | README; Windows ACL policy and test fixes for CI (DECISIONS #58); Dependabot `@types/node` rule (#59) |
| `ee3e791` | **M6**: risk engine, rules file, redaction (DECISIONS #60–64) |
| `04a3530` | GitHub CLI in the dev container, logged out by default (DECISIONS #65) |
| `16c853d` | Status: resume-here handoff |
| `456a4d0` | **M7a**: search (API, CLI, UI), risk feed, files view, live updates (SSE), command palette, deep links (DECISIONS #66–70) |
| `2544140` | **M7b**: export (HTML/MD/JSON), Playwright e2e in CI (DECISIONS #71–74) |
| `369dfcc` | **M8**: hook, spool adapter, cross-source merge, `setup claude-code`, `doctor`, MSRV 1.89 (DECISIONS #75–80) |
| `46a23c4` | Renaming checklist (DECISIONS #81) |
| `b60a8e6` | The first rename from the working name, compatibility for the old name, `docs/MAINTAINER_TODO.md` (DECISIONS #82) |
| `e450406` | LICENSE, NOTICE, SECURITY, CONTRIBUTING, MAINTAINERS, CHANGELOG, issue and PR templates, `public-safety` CI job (DECISIONS #83) |
| `857c0bb` | `helmlock demo`, `helmlock purge`, `docs/architecture.md` (DECISIONS #84–86) |

### M2 results (in the dev container, 2026-12-02)

| Check | Result |
|---|---|
| `cargo fmt`, `clippy -D warnings` | clean |
| `cargo test --workspace` | all pass (unit, adapter snapshots, store end-to-end, CLI binary) |
| web lint, typecheck, tests | clean, 2 tests pass |
| Smoke test against a local transcript directory (throwaway DB, aggregate checks only) | clean: no malformed or unknown records; re-import is a no-op; no orphan results; every subagent event linked |
| `helmlock up` live mode | new files and appended lines appear within about 1 s |

What M2 delivers:
- **`crates/ingest`:**
  - `jsonl` is a generic incremental reader: cursor = offset after the last `\n` plus a head hash over `min(4 KiB, offset)`; partial lines are left for the next poll; rewrites and truncation trigger a rescan.
  - `adapters/claude_code.rs` normalizes the transcripts, and `watch` is notify plus a 5 s polling fallback.
- **`crates/store`:** `IngestWriter` (an `ObservationSink`) writes blobs (zstd), session upserts, events, `file_touches` and `message_usage`. Events and the cursor commit atomically, and session aggregates are recomputed on commit.
- **`crates/core`:** `time::parse_rfc3339_ms` and `preview::{make_preview, redact}`. `redact` is still pass-through, to be replaced in M6.
- **`helmlock import [--path]`** (projects dir, project dir, or one file) and **`helmlock up`** (import, then watch; the server comes in M3).
- **Tests:**
  - fixtures in `crates/ingest/tests/fixtures/projects/-tmp-demo/` (byte-exact via `.gitattributes`): normal, edits+spill, subagent, messy;
  - insta snapshots in `crates/ingest/tests/snapshots/`;
  - store end-to-end in `crates/store/tests/import.rs`;
  - the CLI binary in `crates/cli/tests/import.rs`.

Known gaps carried forward:
- **Not yet written by M2:** FTS rows (M7) and ledger rows (M5, which backfills from the retained raw blobs).
- **Subagent `.meta.json` timing:** it's read when the subagent file is polled. If it appears *after* the subagent's first lines were imported, those early events keep `parent_id = NULL`; later events are linked. This only matters in live mode, so revisit in M8.
- **Dedupe on conflict is "first wins"** (no field merging yet; M8).
- **No 1 GB benchmark yet** (M9).

### M3 results (2026-12-02)

- **`crates/server`:**
  - auth flow, Host/Origin/Sec-Fetch-Site guards, CSP and security headers;
  - `/api/v1/{meta, sessions, sessions/{id}, sessions/{id}/events}`;
  - the embedded UI (`build.rs`) with client-side-route fallback;
  - `start()` on 127.0.0.1 in its own thread. The API is documented in `docs/api.md`.
- **`crates/store/src/read.rs`:** serializable `SessionSummary`/`EventView`/`EventPage`, plus `Store::open_read_only`, which refuses a different schema version.
- **`helmlock up`:** imports, serves, prints the sign-in link, opens the browser (`--no-open` to skip) and keeps watching.
- **Tests (`crates/server/tests/api.rs`):**
  - unauthenticated and forged-cookie refusal;
  - Host rebinding variants, Origin and `Sec-Fetch-Site`, `405` for POST;
  - paging and order, call/result joins, hunks;
  - hostile content comes back only as JSON data;
  - a real-socket test of `start()`.
- **Verified by hand:** `up --no-open` on the fixtures, then curl: login 303 + cookie → index (CSP) → hashed JS asset (immutable) → API; no cookie → 401; foreign Host → 403.

### M4 results (2026-12-02)

- **Sessions list (`/`):**
  - a virtualized table: title, project, branch, start, duration, models, actions, files, risk badge, cost;
  - a filter box (`/` focuses it) and a project filter; `j`/`k`/`Enter`;
  - empty and no-match states that say what to do.
- **Session replay (`/sessions/:id`):**
  - a metadata header (project, branch, time and duration, counts, tokens and cost, models);
  - a virtualized timeline with prompt, assistant (safe markdown), thinking (collapsed), tool cards (per-tool icon, one-line summary, exit-code chip labeled **best-effort**, duration, collapsible output, inline diffs, created-file content), nested subagent cards, and system and error rows;
  - risk glow (ring by severity) and a minimap that is a clickable scrubber with risky ticks in risk colors;
  - `j`/`k`, `n`/`N` (risky), `g`/`G`.
- **Errors:** "Sign-in link needed" on 401, not found, and server down, each with next steps.
- **Tests (Vitest):**
  - timeline join and nesting, the router and formatting;
  - XSS payloads (script, `onerror` img, `javascript:` links, hostile file names and outputs) stay inert in Markdown and in every expanded card;
  - list filter and keyboard open; replay keys; event paging; 401 and empty states.
- **Contract check (ad hoc):** the real server's JSON for the fixtures, rendered through the timeline, joined every call with its result and nested the subagent's 3 steps.
- **Dev loop:** `helmlock up --no-open --port 7777` plus `pnpm -C web dev`. Vite proxies `/api` and `/auth` (open the sign-in link on port 5173).
- **Not verified here:** visual polish in a real browser. The container has no browser, so screenshots and Playwright come in M7. Please give it a look with `helmlock up`.

### M5 results (2026-12-02)

- **`core`:**
  - `jcs` (restricted RFC 8785) and `ledger`: the record format, chain hash, an incremental `ChainVerifier` with precise break reasons, and Ed25519 checkpoints;
  - `time::format_rfc3339_utc`.
- **`store`:**
  - migration 0003;
  - `ledger` (identity: chain id, private key file, recorded public key; append; checkpoint policy; `verify` over records, blobs and checkpoints);
  - `IngestWriter` chains each new raw record in the same transaction and checkpoints on commit and at import end.
- **`cli`:** `helmlock verify` prints what it checked and either `OK` or `FAILED at record N: <reason>` (exit 1). A swapped key is reported.
- **Tests:**
  - exhaustive tamper tests in core;
  - store end-to-end tamper tests: an edited record, deleted middle and tail records (caught by a checkpoint), swapped and missing blobs, a forged checkpoint, a replaced key;
  - a CLI verify test.
- A smoke test against a local transcript directory (throwaway DB, pass/fail only) passed: import, then `verify` OK.

## Public-repo safety (2026-12-02)

`docs/PUBLIC_REPO_SAFETY.md`, `scripts/check-public-safety.sh`, and local `pre-commit`/`pre-push` hooks; see CLAUDE.md rule 6. History was rewritten (unpushed) to remove facts derived from real transcripts. **Every clone needs the hooks and `.git/info/safety-patterns` set up** (instructions in that doc).

First push to `github.com/helmlock/helmlock` on 2026-12-02, after a clean `--history` scan. **CI after the first push:** the Windows job failed `windows_acl_is_protected_and_single_user`. On the runner, a new directory gets *explicit* SYSTEM and Administrators entries from the default DACL, and `/inheritance:r` doesn't remove explicit entries. The fix is DECISIONS #58, with a language-independent SDDL test. It has only been verified by Windows CI, since the container can't build for Windows. The GitHub API returns 404 for this repo from the container, so CI results have to be relayed by the user.

`README.md` now exists. It must be updated with every milestone (CLAUDE.md workflow step 5).

### M6 results (2026-12-02)

- **`core::redact`:** secret patterns with `[REDACTED:kind]`, run before truncation; re-applied to stored previews when the patterns change.
- **`core::shell`:** a POSIX and PowerShell lexer that produces simple commands, with wrappers stripped.
- **`core::risk` + `rules/default.toml`:** about 30 built-in rules, plus a user `rules.toml` (add, override, disable). The README example is tested.
  - per-command matching, conservative outside-the-project logic, first-seen domains and MCP servers;
  - redacted evidence in every explanation;
  - OWASP ids marked unverified (DECISIONS #64).
- **`store`:**
  - tags new events at write time and rolls up session `risk_max`/`risk_counts`;
  - `risk::refresh` on open re-redacts and re-tags when the redaction version or rule fingerprint changes;
  - a broken `rules.toml` gives a clear error.
- **API:** `risks[]` on events.
- **UI:** a visible "Risk findings" list on risky cards (severity, title, explanation with evidence, "OWASP … (unverified)", a "heuristic" label), and a count on the session badge.
- **Tests:**
  - core: about 45 shell, PowerShell and file cases with their expected rules; redaction formats and false-positive guards;
  - store end-to-end: a generated risky session, with tags, rollups, redaction versus raw, re-tagging on rule change, re-redaction on upgrade, and a broken-rules error;
  - API and UI tests.
- A smoke test against a local transcript directory (throwaway DB, categories only) passed: import, `verify` OK, rules fired, and no raw tokens in explanations.

### M7a results (2026-12-02/03)

- **Search:**
  - `store::search`: the query parser (terms, phrases, `tool:` `kind:` `path:` `risk:` `project:` `session:` `after:` `before:`), FTS rows from redacted previews (indexed at ingest; rebuilt or backfilled on start via `FTS_VERSION`), and highlight segments.
  - `helmlock search` CLI: terminal-safe output, grep-like exit codes.
- **API:** `/search`, `/risks`, `/risks/summary`, `/files`, `/files/touches`, and `/stream` (SSE `ready`/`change` from a polled change token). Documented in `docs/api.md`.
- **UI:**
  - nav (Sessions, Search, Risks, Files);
  - a Search page (URL-driven, `<mark>` highlights, inline query errors);
  - a Risk feed (rules with counts and "unverified"/"heuristic" labels, filter by rule);
  - a Files view (most touched or most recent, expandable history);
  - a Live indicator with auto-refetch, the Ctrl/Cmd+K command palette, and deep links `?event=`.
- **Bug found and fixed during verification:** the server runtime had no timer driver, so SSE never streamed on the real server. In-process tests missed it. Fixed with `enable_time()`, and a real-socket SSE assertion now guards it.
- **Tests:**
  - query parser; API endpoints (search filters, 400s, risks, files, auth on every new route); SSE in-process and over a real socket;
  - CLI search, including an ANSI-escape injection test;
  - UI: search highlights inert, risk feed filter, files history, palette, deep link, live refetch.
- A smoke test against a local transcript directory (throwaway DB, exit codes only) passed: four searches, no escape bytes, `verify` OK.

### M7b results (2026-12-03)

- **Export (`helmlock_server::export`):** JSON (the API shapes), Markdown (all transcript text in unbreakable code), and HTML. The HTML is a second Vite build (`vite.export.config.ts` → `dist/export/export.{js,css}`), inlined under a CSP of `default-src 'none'` plus a SHA-256 hash for the script and style, with an escaped inert JSON data block.
  - **CLI:** `helmlock export <session> [--format] [-o] [--no-redact]` (JSON-only raw records, owner-only file).
  - **API:** `/sessions/{id}/export?format=` (always redacted, attachment).
  - **UI:** HTML/Markdown/JSON download links in the session header.
- **Tests:**
  - unit tests (base64 vectors, script-safe JSON, unbreakable Markdown code);
  - API export (hash equals what a browser computes, no `src`/`href` attributes, inert data, round trip, 400/404/503);
  - CLI (formats, `--no-redact` rules and 0600, errors, default HTML path);
  - UI (download links, the export view rendered inertly).
- **Playwright (CI `e2e` job, Chromium):** sign-in and token removal, Host refusal, replay and `j`, search highlight to deep link, live update, and the **HTML export opened from `file://` with no console or CSP errors and no network requests**. The global setup was verified locally against the real binary; the browser part runs only in CI.
- Smoke test against a local transcript directory (throwaway DB, exit codes only): all three formats exported, and the HTML carries the strict CSP.

### M8 results (2026-12-03)

- **`ingest::hook` + `helmlock hook`:** a stdin deadline (1.5 s, measured), a 16 MiB cap, one locked append per payload to `spool/<sanitized session>.jsonl` (0600), silent, and always exit 0 (even on a never-closing stdin, garbage, or a path-traversal session id).
- **`adapters::claude_hook` (`HookSpoolAdapter`):** spool lines become events with the transcript's dedupe keys. UserPromptSubmit, Pre/PostToolUse and PostToolUseFailure produce events; the other hooks only update session bounds.
- **Merge (`store::ingest`):** `Upsert::{Inserted, Merged, Unchanged}`. Merges fill blanks and union `sources`, then re-tag the merged row (tags accumulate) and re-index it. Tested in both arrival orders, plus rescans.
- **`setup claude-code`** (install, `--dry-run`, `--remove`, `--settings`) and **`doctor`**. `serde_json/preserve_order` keeps the user's settings key order.
- **`up`** watches the transcripts **and** the spool. Measured: a hook payload appeared in the running server in ~0.3 s. `import` also imports the spool, even when there's no transcripts dir. That bug was found by a test and fixed.
- **MSRV 1.89** (std file locking).
- **Tests:** hook unit tests (8 threads × 50 × 20 KB lines, no torn lines), spool parsing, merge in both orders, setup (pure plan, files, backups, invalid JSON, stale path, remove, Windows verbatim paths), doctor, and CLI end to end (hook deadline and junk, setup/doctor round trip).
- Not verified here: Windows behavior of the hook and setup beyond unit tests (CI runs them on Windows).

## Next: M9, demo, packaging, docs, performance, fuzzing

From the plan:
- **`helmlock demo`:** done (DECISIONS #84). Still to do: a README GIF from it (needs a screen recorder on the maintainer's machine).
- **Packaging:** a cargo-dist config (release binaries for macOS/Linux/Windows, a Homebrew formula, an npm installer) **without publishing**; the user releases. This needs the **published name** decided (`helmlock` is probably taken).
- **Docs:** done: `LICENSE`, `NOTICE`, `SECURITY.md`, `CONTRIBUTING.md`, `MAINTAINERS.md`, `CHANGELOG.md`, `docs/architecture.md`.
- **Performance:** generate 1 GB of transcripts, measure import time, DB size and FTS index size, and keep typical queries under 100 ms. Consider parallel parsing only if needed.
- **Fuzz targets** for the transcript and spool parsers (nightly; CI only).
- **`purge`:** done (DECISIONS #85).
- **Cleanup:** the duplicated JSONL poll loop in `claude_code.rs` and `claude_hook.rs` could share one generic function.

## Claude Code transcript format (learned from real files; not written down elsewhere)

Source: structural analysis of real Claude Code transcripts. Only key names and record types were inspected, never content. **The format is not a stable API**, so match only what's needed and tolerate everything else.

### Layout

```
~/.claude/projects/<encoded-cwd>/
  <sessionId>.jsonl                      main transcript
  <sessionId>/subagents/agent-<id>.jsonl subagent transcript
  <sessionId>/subagents/agent-<id>.meta.json
       {"agentType","isBuiltIn","description","toolUseId","spawnDepth",
        "requestShape","model","finished",...}  -> toolUseId links to the
        parent's Agent tool_use => parent_id of the subagent's events
  <sessionId>/tool-results/<random>.txt  spilled large tool outputs
  memory/*.md                            NOT transcripts, ignore
```

`<encoded-cwd>` looks like `C--Users-<you>-projects-helmlock` (the cwd with path separators and `:` replaced by `-`). Don't decode it; use the `cwd` field.

### Record `type`s seen

There are 21 types. Most are undocumented internals.

- **Used:**
  - `user`, `assistant`
  - `system` (`subtype` seen: `turn_duration`, `away_summary`)
  - `ai-title` (`aiTitle` is the session title)
  - `cost-state`: `totalCostUSD`, `modelUsage`, `totalLinesAdded`, `totalLinesRemoved`, `totalDuration`, `totalAPIDuration`, `totalToolDuration`
  - `session-owner` (`accountUuid`, `organizationUuid`)
  - `permission-mode`
  - `attachment`, which has many subtypes (`attachment.type`, for example `edited_text_file`, `date`, `plan_mode`, `queued_command`, `environment`). Mostly skip; maybe use `edited_text_file`.
- **Skip silently** (known, not useful): `api-request`, `api-request-blob`, `api-request-shape`, `data-flow-records`, `atis-latch`, `mode`, `tools-used`, `last-prompt`, `agent-name`, `queue-operation`, `file-history-snapshot`, `file-history-delta`.
- **Anything else:** count it as unknown and warn once per type.

### Common fields on `user`/`assistant`/`system`/`attachment`

`uuid`, `parentUuid`, `sessionId` (sometimes also `session_id`), `timestamp` (RFC 3339), `cwd`, `gitBranch`, `version`, `isSidechain`, `agentId` (in subagent files), `userType`, `entrypoint`, `slug`, `promptId` (on `user`).

### Assistant records

- **One API message is split across several lines**, one content block per line. They share `message.id` and are distinguished by `apiBlockIndex`, which is a natural `block` for the dedupe key.
- **`message.usage` is repeated on every line**, so count tokens once per `message.id`.
- `message` has `model`, `id`, `content[]`, `stop_reason` and `usage` (`input_tokens`, `output_tokens`, `cache_read_input_tokens`, `cache_creation_input_tokens`, …).
- Content block types are `text`, `thinking` and `tool_use` (`id` = `toolu_…`, `name`, `input`).
- Other top-level fields: `requestId`, `isSidechain`, `agentId`.

### User records

- `message.content` is a **string** for a real user prompt. It can also be an **array of `tool_result` blocks**: `tool_use_id`, `content` (a string **or** an array of `{type:text,text}`), and sometimes `is_error`.
- `isMeta: true` marks injected or meta messages, which shouldn't count as prompts.
- **Subagent transcripts reuse the parent prompt's `promptId`** on the subagent's task prompt (seen consistently in real subagent transcripts). So `Prompt` dedupe keys are main-thread only (DECISIONS #40).
- `toolUseResult` is the structured result, and its shape varies by tool. **It is sometimes a plain string**, for example on errors or rejections.
  - **Bash / PowerShell:** `stdout`, `stderr`, `interrupted`, `isImage`, `noOutputExpected`, sometimes `persistedOutputPath` and `persistedOutputSize` (spilled output), `bashEditDiff`, `gitOperation`. There is **no exit code field**. On failure, the `tool_result` text starts with `Exit code N` and `is_error: true`. Parse that (best-effort). Without an error, record 0 as `inferred_success`.
  - **Write / Edit:** `type`, `filePath`, `content`, `structuredPatch` (diff hunks ready to use: `oldStart`/`oldLines`/`newStart`/`newLines`/`lines`), `originalFile`, `userModified`.
  - **Read:** `type`, `file`.
  - **WebFetch:** `url`, `code`, `codeText`, `bytes`, `durationMs`, `result`.
  - **Agent** (subagent): `agentId`, `agentType`, `status`, `content`, `totalDurationMs`, `totalTokens`, `totalToolUseCount`, `usage`, `toolStats`.
  - **AskUserQuestion:** `questions`, `answers`. **ToolSearch:** `matches`, `query`.
  - A user rejection looks like the text "The user doesn't want to proceed…" with `is_error`.
- Other fields: `sourceToolAssistantUUID` (links the result to the assistant line), `permissionDecision`, `sandboxed`.

### Tool names seen

`Bash`, `PowerShell`, `Read`, `Write`, `Edit` (not seen in these samples, but expected), `WebFetch`, `Agent`, `AskUserQuestion`, `ExitPlanMode`, `ToolSearch`. MCP tools are named `mcp__<server>__<tool>`.

## Other findings to reuse later

- **Hooks (for M8):**
  - The stdin JSON has `session_id`, `prompt_id`, `transcript_path`, `cwd`, `permission_mode`, `hook_event_name`, and `agent_id`/`agent_type` inside subagents.
  - PostToolUse adds `tool_name`, `tool_input`, `tool_response`, `tool_use_id`, `duration_ms`. PostToolUseFailure adds `error`, `is_interrupt`, `duration_ms`. UserPromptSubmit adds `prompt`.
  - Settings shape: `hooks.<Event>[].{matcher, hooks:[{type:"command", command, timeout, async}]}`.
  - Exit code 2 blocks; anything else is non-blocking. The default timeout is 600 s. `async: true` runs in the background. Matching hooks run in parallel.
  - Files: `~/.claude/settings.json`, `.claude/settings.json`, `.claude/settings.local.json`.
- **OTel (roadmap only):**
  - Env vars: `CLAUDE_CODE_ENABLE_TELEMETRY=1`, `OTEL_LOGS_EXPORTER=otlp`, `OTEL_EXPORTER_OTLP_LOGS_PROTOCOL`, `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT=http://127.0.0.1:4318/v1/logs`.
  - Content is opt-in through `OTEL_LOG_TOOL_DETAILS` and `OTEL_LOG_USER_PROMPTS`.
  - Events: `claude_code.user_prompt`, `.tool_result` (`tool_use_id`, `duration_ms`), `.api_request` (`cost_usd`), and others. The correlation attributes `session.id` and `prompt.id` line up with the dedupe key.
  - **Repo-level `.claude/settings.json` can't set the exporter vars**, so user-level settings are required.
  - The user wants future `setup` to refuse to overwrite existing OTEL config.
- **IETF draft-sharif-agent-audit-trail-11** is an individual draft with no IETF standing. Its fields and our mapping are in docs/event-schema.md. It hashes the previous record with SHA-256 over JCS. Its notion of a witness is external anchors (TSA, SCITT, transparency log).
- **OWASP Agentic Top 10 (2026):** the PDF couldn't be read. Verify the ASI01–ASI10 IDs and titles on genai.owasp.org before M6 ships rules.

## Gotchas hit so far

- **The repo is SHA-256.** GitHub refuses a push from a SHA-1 repo ("does not support this repository's hash algorithm"). It was converted with `git fast-export | git fast-import` into a `--object-format=sha256` repo. Git 2.47 handles it fine.
- **Commit identity:** `momo774 <momo774@users.noreply.github.com>` is set in the repo config (the container's global gitconfig differs). Commit with `TZ=UTC` so no timezone leaks. A new clone has no repo config, so set it again there.
- **macOS's built-in bash 3.2** runs the safety hooks (`#!/usr/bin/env bash`). With `.git/info/safety-patterns` missing or empty, `scripts/check-public-safety.sh` stops with `personal_patterns[@]: unbound variable`, because bash 3.2 treats an empty array as unset under `set -u`. Workaround: create the patterns file, which every clone needs anyway. Fix (its own reviewed commit): loop over `${personal_patterns[@]+"${personal_patterns[@]}"}`.
- The bundled SQLite rejects double-quoted string literals (`"x"`); use single quotes. For ad-hoc DB checks in the container (there's no `sqlite3` CLI), Node 24's `node:sqlite` works read-only.
- In `perl -pe 's|…|…|'`, a `\|` inside the pattern is alternation, not a literal pipe, and it silently matched at the start of a file once. Use another delimiter.
- `offset` is an SQL keyword. The column is called `byte_offset`.
- FTS5 trigram queries must be quoted phrases (`"\"id_rsa\""`), and need at least 3 characters.
- `sha2` 0.11 works with `hex::encode(&digest[..16])`.
- On Windows the data-dir ACL is set through `icacls` with the SID from `whoami /user /fo csv /nh`. The test asserts exactly one ACE and no inherited entries. It passed on Windows.
- Cargo 1.100 warns on unused deps and unused workspace deps, and CI runs `RUSTFLAGS=-D warnings`, so keep the manifests tight.
- Some GitHub Actions use annotated tags, so pin the peeled commit (`git ls-remote … refs/tags/vX^{}`), not the tag object.
- The web lint bans `dangerouslySetInnerHTML` and `innerHTML`/`outerHTML` assignment. Don't disable it.
- In bash heredocs inside tool calls, long multi-file scripts with JSX quoting broke once. Write files with the file tool instead.
- In the dev container, the pnpm store (`/cache/pnpm-store`) and `node_modules` are on different volumes, so pnpm copies instead of hard-linking. `post-create.sh` warns if pnpm ignores the store setting; it's set through both `npm_config_store_dir` and `pnpm_config_store_dir`, because the env-var prefix wasn't verified for pnpm 12.

## Open questions (ask the user when relevant; don't block on them)

- ~~Repository URL~~: resolved; `https://github.com/helmlock/helmlock` (in `Cargo.toml`).
- ~~Product name~~: `helmlock` / package `helmlock` (DECISIONS #82).
- **OWASP ASI IDs:** shipped marked "unverified" (user chose this, DECISIONS #64). Verify against the official list before release (or allowlist genai.owasp.org).
- **pnpm build-script approvals:** settle them once the first `pnpm install` has run in the container.
- **Dev container firewall:** whether to keep the VS Code marketplace and server domains. They were added beyond the requested list; the user hasn't objected yet.

## Decisions in progress (not yet in DECISIONS.md)

None. The M2 choices are recorded as DECISIONS #33–43.
