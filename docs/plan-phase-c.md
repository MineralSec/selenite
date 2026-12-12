# Phase C plan: enforcement, approvals and SIEM

_Status: **approved 2026-12-07, with every recommended decision adopted** (DECISIONS #137). Every milestone is done (DECISIONS #138 to #155); [phase-c-dod.md](phase-c-dod.md) checks the definition of done and lists what the maintainer still has to confirm. [status.md](status.md) has the table. The research behind it is in [research/phase-c.md](research/phase-c.md). The design decisions are DECISIONS #124–#136, and the answers to the maintainer's questions (D1–D16) are at the end of this file._

## Positioning

helmlock is **the security team's tool for AI coding agents.** It explains *why* an agent did something, asks the *right human* with that context, and lands in the SOC with the investigation already done.

Other hook-based tools already enforce policy before an action runs, ask for approval, keep signed audit trails, and, in one case, export to SIEMs. Phase C matches those table stakes and differentiates on what only helmlock has:

| Differentiator | What it means in Phase C |
|---|---|
| **The causal chain** | Rules can match on *where an action came from* (C2): an injection-flagged page earlier in the turn, a secret read 20 seconds ago, a domain first seen this session. Every approval, block message and SIEM event carries a one-sentence "why" built from the chain. |
| **Secret fingerprint tracking** | "This command sends the Stripe key read from `.env` to a host that isn't Stripe" is a rule condition, not a regex over the command line. |
| **The investigation UI** | Every decision, approval and SIEM event links to the exact replay moment. The simulator shows what a rule would have done on the recorded history before it is switched on. |
| **The free self-hosted team server** | Org policy, team approvals and central SIEM export run on the server the team already hosts. |

**Not the goal:** breadth (many agents, frameworks, sandboxing). An agent is added only if replay, findings and enforcement all work for it.

## Principles

1. **Observe by default.** Every built-in rule ships as `observe`. Nothing a user's rules match is blocked until the user switches that rule, by name, to `warn`, `guide`, `ask` or `block`.
   - **One exception: self-protection** (C4). It blocks only actions on helmlock's own files, hook entries and commands, which no normal task needs, and without it an agent can switch helmlock off. This is decision D1 below (adopted).
2. **Never make the agent unusable.**
   - The decision takes under 30 ms at p99 for a typical shell command, measured and published (C1).
   - Every block says what was blocked, which rule did it, and what to do instead.
   - `helmlock pause` suspends enforcement, not recording, during an incident.
3. **The hook never depends on anything that can be slow or absent.** Policy is evaluated in the `helmlock` process the agent starts. It never needs `helmlock up`, never waits on a SIEM, and never touches the network, except a team approval the user has configured.
4. **Every decision is evidence.** Each one becomes a ledger record (a *receipt*) with the rule, the phase and the outcome. A post-execution finding is marked **detected, not prevented**.
5. **Local-first, no telemetry, free and open source.** Everything in Phase C is Apache-2.0. Possible future enterprise features (SSO/SAML, SCIM, compliance report packs, a hosted service) are not part of it.
6. **Honest about limits** in every doc: what a hook can't see, what self-protection can't stop, what a heuristic misses.

## What Phase C builds on

| Already there | Where | Phase C use |
|---|---|---|
| TOML rules with conditions, severities and control tags | `core::risk`, `rules/default.toml` | Rules gain a `decision`, `message`, `guidance` and provenance conditions. |
| POSIX and PowerShell lexer with wrapper stripping | `core::shell` | Pre-execution matching and self-protection; extended to unwrap `bash -c`, `eval`, `pwsh -EncodedCommand` and others. |
| Prompt-injection detector with confidence | `core::injection` | Session context: "an injection-flagged input is in this turn". |
| Secret fingerprints (HMAC, per install), seen → sent | `core::secrets`, `store::secrets` | Session context: "this action sends a secret seen earlier", "to an unexpected destination". |
| First-seen domains and MCP servers | `seen_entities` | "First contact" conditions. |
| Causal chain builder | `core::chain` | The one-sentence "why" in approvals, block messages and SIEM events. |
| Hook with a 1.5 s deadline that spools to `spool/<session>.jsonl` | `ingest::hook` | Becomes the decision point; the spool is the append-only source of session context. |
| `setup claude-code`, `doctor` | `cli::setup`, `cli::doctor` | Become `install`/`uninstall` for every agent, and hook-integrity checks. |
| Hash-chained ledger with Ed25519 checkpoints | `core::ledger`, `store::ledger` | Receipts for decisions and approvals. |
| Team server: orgs, roles, sync, per-device chains, Slack/webhook/OTLP destinations | `server::team`, `server::alerts` | Org policy, team approvals, central SIEM export. |

## Architecture

```
 agent (Claude Code, Codex, Cursor, Gemini CLI, …)
   │ hook: pre-tool / post-tool / prompt-submit / session start, end
   ▼
 helmlock hook --agent <a>  (one short-lived process per hook call; no daemon needed)
   1. read stdin (deadline, size cap) ──► protocol adapter: payload → Action
   2. append the raw payload to spool/<agent>-<session>.jsonl            (as today)
   3. evaluate:  self-protection (compiled in, always on)
                 grants (earlier approvals)                     policy layers:
                 rules + decisions ◄── session context            built-in ◄ org floor (C8)
                                        (spool fold, cached,       ◄ managed (C8) ◄ project
                                         MAC-checked)              ◄ user rules.toml, presets
   4. ask?  native prompt ─or─ out-of-band queue (local UI, notification; team server in C8)
   5. append a signed receipt to the spool; render the agent's reply (JSON/exit code)
   │
   ▼ (later, asynchronously; never in the hook path)
 helmlock up / import ──► IngestWriter ──► ledger (receipts chained, checkpointed)
                                       ──► decisions, approvals, integrity tables
                                       ──► sink dispatcher ──► Splunk, Sentinel, Elastic,
 helmlock server (team) ◄── sync ──────────────────────────► Datadog, syslog/CEF, OCSF,
                                                              S3, OTLP, webhook
```

### Components

- **`core::policy`** (pure, new): decisions and their precedence, rule extensions (`decision`, `message`, `guidance`, `context`), layer merging, presets, grants matching, and the "why" sentence builder. Shares `core::risk` matching so the hook, the importer and the simulator can never disagree.
- **`core::guard`** (pure, new): self-protection. Protected-path sets, path normalization (POSIX, Windows and PowerShell forms), and command unwrapping. Compiled in; not loaded from files, so a broken or deleted policy can't turn it off.
- **`crates/hooks`** (new crate `helmlock-hooks`, with I/O): the hook runtime.
  - Per-agent **protocol adapters**: payload → `Action`, `Decision` → the agent's stdout/exit code.
  - **Session context**: folding the session spool into a small MAC-protected state file (C2).
  - **Receipts**, fail modes, `pause`, the approval queue client, and the **coverage table** (C5) as data.
  - It depends on `core` and reads the SQLite store read-only (cross-session secret sightings and first-seen entities). Dependency direction: `cli → server → hooks → store → ingest → core`.
- **`crates/sinks`** (new crate `helmlock-sinks`, C7): the canonical security event, one encoder per destination, the dispatcher (cursor, batching, retry, backoff). Used by `helmlock up` on a laptop and by `helmlock server`.
- **`content/`** (C7): the detection content pack (Sigma rules, converted searches and rules per SIEM, dashboards), versioned, with tests.
- **`crates/verify`** (C9): the standalone evidence verifier, plus an offline HTML verifier page.

### The hook path, step by step

1. **Read** stdin with the existing deadline (1.5 s) and 16 MiB cap.
2. **Spool first.** The raw payload is appended to the session spool before anything is evaluated, exactly as today. A crash during evaluation still leaves the record.
3. **Fast path.** If the event isn't a decision point (session start, stop, a post-tool event with no `guide` rule that applies), exit now. If no enabled rule has a decision above `observe` and self-protection doesn't apply, exit now.
4. **Evaluate** in this order, stopping early when the result can't change:
   1. self-protection (C4);
   2. static rule conditions (kind, tool, command, path, url, text), prefiltered by event kind;
   3. only for rules whose static conditions matched and that have `context` conditions: load the session context (C2) and evaluate those;
   4. grants (C3) lower the decision of the rules they cover.
5. **Combine** matched rules: the strictest decision wins (`block > ask > guide > warn > observe`). Messages and guidance are concatenated in that order, capped.
6. **Ask** if needed (C3), then **write the receipt** and **render** the agent's reply.
7. **Fail mode** if anything above fails or overruns its internal budget (see "Fail modes").

### What never happens in the hook path

- No network call, except a team approval request when the user configured one (C8).
- No SIEM delivery: sinks read the store later, so a dead sink can't add latency (C7).
- No write to the SQLite database: the hook writes the spool and its own state files only. The database is opened read-only, and only when a rule needs cross-session context.
- No telemetry.

## Policy format (C1, C2)

### Decisions

| Decision | What happens before the action | What the user sees | What the agent sees |
|---|---|---|---|
| `observe` (default) | Runs. Recorded and flagged, as today. | Nothing new. | Nothing. |
| `warn` | Runs. | A warning in the agent's UI where the agent supports one; always in helmlock. | Nothing. |
| `guide` | Runs. | As `warn`. | The rule's `guidance` text, as context for its next step. |
| `ask` | Waits for a human (C3). | An approval prompt with the "why". | On denial: the `message` and `guidance`. |
| `block` | Doesn't run. | The `message`. | The `message` and `guidance` (what to do instead). |

Precedence when several rules match: **block > ask > guide > warn > observe.** The receipt lists every matched rule, not just the winner.

### Rule fields

Existing rules keep every field. New, all optional:

```toml
[[rule]]
id = "secret-read.ssh"
# ... existing conditions ...
decision = "observe"                 # observe | warn | guide | ask | block
message  = "Reading SSH private keys is blocked by your helmlock policy."
guidance = "Don't read private keys. If you need SSH access, ask the user to run the command, or use ssh-agent."
phase    = "pre"                     # pre (default for tool calls) | post | prompt
```

Switching a built-in rule to enforce, in `rules.toml`, without restating it:

```toml
[decisions]
"secret-read.ssh"   = "block"
"rce.pipe-to-shell" = { decision = "ask", guidance = "Download the script first and show it to the user." }
```

- Every built-in rule gets a default `message` and `guidance` written for it (they matter more than the decision: a good block message keeps the agent useful).
- `rules.toml` keeps working unchanged. A broken file never silently weakens enforcement (see "Fail modes").
- **Phases.** A pre-execution rule can prevent. A post-execution rule (for example `injection.instructions-in-output`, which needs the output) can only `observe`, `warn` or `guide`; `ask` and `block` on a post rule are refused at load time with a clear error, because they would promise prevention that can't happen. Where an agent's post hook can withhold output from the model, that is offered as a separate, documented `redact_output` action in a later milestone, not as `block`.

### Provenance conditions (C2)

Rules gain a `[rule.context]` table of **named conditions**, ANDed with the rule's other conditions:

```toml
[[rule]]
id = "exfil.secret-after-injection"
title = "Secret sent to an unexpected destination after possible prompt injection"
severity = "critical"
decision = "block"
kinds = ["shell_command", "web_fetch", "mcp_call"]
secret_flow = ["network", "mcp"]            # existing: sends a secret seen earlier
message = "Blocked: this would send a secret to a destination that isn't its service, after content flagged as possible prompt injection."
guidance = "Stop and tell the user what you were about to send and where. Don't retry with a different command."

[rule.context]
after_injection = { min_confidence = "medium", within = "session" }
secret_destination = "unexpected"
```

| Condition | True when | Built from |
|---|---|---|
| `after_injection = { min_confidence, within }` | An input flagged as possible prompt injection (at least that confidence) was read earlier in this `turn` or `session`. This is "the causal chain contains an injection-flagged input". | `core::injection` on post-tool outputs, folded into session context. |
| `untrusted_input = { sources, within }` | Content from these sources was read earlier: `web`, `mcp`, `outside_project_file`, `shell_output`. | Post-tool events. |
| `secret_flow` (existing) | The action sends a secret seen earlier (this session or any earlier one). Pre-execution adds **references**: `curl -d @.env`, `-T file`, `< file`, and `$VAR`/`%VAR%`/`$env:VAR` whose value the hook can resolve. | `core::secrets`, session context, store sightings. |
| `secret_destination = "unexpected"` | A sent secret's kind has a known service and the destination isn't it (a Stripe key going anywhere but `*.stripe.com`). `"unverified"`: no known service or no destination host. | New `rules/secret-destinations.toml`, user-extensible. |
| `first_contact = { what, scope }` | First contact with this `domain` or `mcp_server`, in this `session` or `ever`. | Session context, `seen_entities`. |
| `canary` (C9) | The action touches a canary file. | Canary registry. |

**Decision: named conditions, no expression language.** Every condition is a documented, tested function; rules stay auditable by a reviewer who doesn't program; the simulator can explain each match; and there is no parser for an attacker to probe. OR is expressed by writing two rules. If users later need richer logic, CEL is the candidate, behind an explicit opt-in. (Decision D5, adopted.)

### Layers and exemptions

Layers, from first to last: **built-in → org floor (C8) → managed (C8) → project → user.**

- **The strictest decision any layer sets wins.** No layer can loosen another by setting a weaker decision. This is the simplest rule that guarantees "users and projects can't loosen the org floor", and it means a project file in a repository (which the agent can edit) can only tighten.
- **Loosening is explicit:** an `[[exemption]]` names a rule, a scope (command, path, domain, project) and an **expiry**, and records who added it. A layer can mark rules `exemptable = false`, which lower layers can't exempt.
- Project policy lives at `<repo>/.helmlock/policy.toml`, is protected by self-protection like the user's, and can only tighten.

### Presets (C6)

Presets compile to `[decisions]` entries. Each states what it does **not** stop.

| Preset | Does | Does not stop |
|---|---|---|
| `observe-everything` (default) | Every rule `observe`; self-protection on (D1). | Anything. It records and flags. |
| `developer-safe` | `block` secret-file reads and recursive deletes outside the project; `ask` for `curl \| sh`, force pushes, publishes and infrastructure destroys; `guide` after possible injection; `block` the hero exfiltration rule. | Anything that runs inside an allowed program (`npm test` running a malicious script), secrets in unknown formats, new attack patterns. |
| `strict` | `developer-safe`, plus `ask` for first contact with a domain or MCP server, edits to CI and agent config, and package installs; `block` network sends after injection-flagged input. | The same, and it will interrupt more. |

## Session context (C2)

Provenance rules need to know, at pre-execution time and in a few milliseconds, what the agent saw earlier in the session. The design:

- **Source of truth: the session spool.** It is append-only, written only by `helmlock hook`, in the protected data directory, and it already holds every hook payload including post-tool outputs. Nothing new to trust.
- **Derived state:** `state/<agent>-<session>.json`, a compact fold of the spool:
  - the spool length and head hash it covers;
  - the current turn number (from prompt-submit hooks; agents without one use "session" for "turn");
  - injection findings (turn, confidence, source host or path, time);
  - untrusted inputs read (turn, source type, host or path, time);
  - secret fingerprints seen (fingerprint, kind, key name such as `STRIPE_KEY`, source, time), never values;
  - domains and MCP servers contacted.
- **Updating it:** each pre-execution hook that needs context reads the state, checks its MAC and that the spool still starts with the same bytes and is at least as long, then folds only the new spool lines (running the injection detector and secret scanner on new outputs) and writes the state back atomically. Post-tool hooks only append to the spool (about as cheap as today), so they can stay fast.
- **Post-tool hooks become synchronous** when any enabled rule uses context; otherwise a fast agent could start its next tool call before the previous output is spooled. The cost is one append per tool call. (Decision D6.)
- **Integrity: the agent must not be able to reset it.**
  - The state carries `HMAC-SHA256(state key, JCS(state))`; the key lives in the data directory, which self-protection keeps the agent from reading or writing.
  - **A missing or invalid state is rebuilt from the spool,** so deleting it gains nothing.
  - **A spool that shrank or changed** (truncated, replaced) is an integrity event (`session_context_reset`), and every context condition then evaluates to **unknown**. Rules at `ask` or `block` treat unknown as *matched* (fail closed); `observe`, `warn` and `guide` treat it as not matched. (Part of decision D2.)
  - Cross-session facts (secrets seen in earlier sessions, domains ever seen) come from the SQLite store, which the agent can't write through any parsed path either.
- **Limits, stated in the docs:** a same-user process the hook never sees (a script the agent wrote and ran through an allowed command) can edit any file the user can. The MAC and the spool checks make that detectable, not impossible; managed mode (C8) moves the data out of the user's reach.
- **Agents whose post hooks don't carry tool output** get context from their transcript instead: the hook reads new transcript lines with the existing adapter, within a time budget. If neither is available, context conditions are `unknown` for that agent, and the coverage table says so.

## Decisions, receipts, fail modes, pause (C1)

### Receipts

Every hook decision above the fast path appends a receipt line to the session spool:

```json
{"v":2,"type":"decision","id":"dec_…","time":…,"agent":"claude-code","session":"…",
 "call":{"tool_use_id":"…","kind":"shell_command","summary":"cat ~/.ssh/id_rsa"},
 "phase":"pre","decision":"block","enforced":true,
 "rules":[{"id":"secret-read.ssh","decision":"block","layer":"user"}],
 "context":{"why":"…","facts":["…"]},
 "policy":{"fingerprint":"…","paused":false},"fail_mode":null,"latency_us":8123,
 "sig":{"key_id":"…","ed25519":"…"}}
```

- `enforced: false` with `phase: "post"` is the **detected, not prevented** marker, shown as such in the UI and in every SIEM event.
- Receipts are **signed individually** (Ed25519 with the existing checkpoint key) when the decision is `ask`, `block`, or an approval answer, so an evidence bundle (C9) can prove them without the database. Others are covered by the ledger chain and its checkpoints.
- The importer chains receipts in the ledger like any observation, links them to the tool-call event by the agent's call id, and fills the new `decisions` table. A checkpoint is forced right after any `block` or approval receipt, closing the "newer than the last checkpoint" gap for exactly the records that matter most.
- Integrity events (hook removed, self-protection triggered, context reset, policy error, pause and resume, enforcement gap) are receipts of `type: "integrity"`.

### Fail modes

What happens when the hook can't decide normally: a panic, a broken policy file that has no last-known-good copy, unreadable context, or the internal budget (2 s, well under every agent's hook timeout) running out.

| The rule that could apply is… | Default on failure | Configurable |
|---|---|---|
| `observe`, `warn`, `guide` | **Fail open:** allow, record the error. | per decision type |
| `ask` | **Fail closed:** deny with a message explaining how to approve or pause. | per decision type |
| `block` | **Fail closed:** deny. | per decision type |
| Self-protection | **Fail closed.** | no |

- "Could apply" is decided by the cheap prefilter (event kind and tool), so an unrelated `block` rule never makes a failure close.
- **Last-known-good policy:** each time policy compiles, a copy is kept. A broken `rules.toml` falls back to it (and to built-ins if there is none), raises an integrity event, and `doctor` reports it. A broken file never silently weakens enforcement and never stops the agent.
- **The agent's own timeout:** most agents treat a hook timeout as a non-blocking error, which means *fail open*. The internal budget is therefore far below the agent's timeout, and `install` sets the agent's timeout explicitly. Hook-side fail behavior per agent is in the coverage table.
- Configuration (`policy.toml` or `rules.toml`):
  ```toml
  [fail]
  observe = "open"   # warn and guide likewise
  ask     = "closed"
  block   = "closed"
  ```

### `helmlock pause`

- `helmlock pause [--for 30m] [--reason "…"]` suspends enforcement of user, project and preset rules for a bounded time (default 1 hour, maximum 24 hours). Recording continues; receipts say "would have blocked (paused)".
- **Self-protection stays on** during a pause; otherwise a pause is a way to disable helmlock.
- The pause file is MAC-protected, carries its expiry, and its start and end are integrity receipts. `helmlock resume` ends it early.
- The agent can't run `pause` (self-protection); the org floor can forbid pausing (C8).

## Hook protocol per agent

From the official docs (and source, where the agent is open source) as of 2026-12-06; details and links in [research/phase-c.md](research/phase-c.md#1-agent-hooks). Everything here is re-verified against the real agents in milestone C1 by capturing synthetic sessions (never committed), because several of these behaviors are documented only in source code or changelogs.

| | Claude Code | Codex CLI | Cursor (Agents Window; now "Grok Build") | Gemini CLI | Copilot CLI (added in C5) |
|---|---|---|---|---|---|
| **Pre-execution hook(s) helmlock installs** | `PreToolUse` (every tool, incl. MCP, WebFetch, subagents), `PreSkillShellCommand` | `PreToolUse` (shell, `apply_patch`, MCP, local tools) | `preToolUse` (all tools), plus `beforeShellExecution`, `beforeMCPExecution`, `beforeReadFile` | `BeforeTool` (every scheduled tool, incl. MCP, web, subagents) | `preToolUse` (shell, read, write, web, subagents; MCP unverified) |
| **Block** | JSON `permissionDecision: "deny"` + reason | exit 2 + **non-empty** stderr (an empty reason fails open) | exit 2 (portable); `permission: "deny"` | exit 2 + **non-empty** stderr | `permissionDecision: "deny"` + reason |
| **Native ask** | `permissionDecision: "ask"` (all tools) | **none** ("ask" is parsed but unsupported and fails open) | `permission: "ask"` on shell and MCP only | undocumented `decision: "ask"` exists in source, **but it can downgrade a Gemini policy deny to a prompt**: not used | `permissionDecision: "ask"` (denied in autopilot) |
| **helmlock `ask` uses** | native, unless `permission_mode` is `bypassPermissions` or `dontAsk` → out of band | out of band | native for shell and MCP; out of band for reads, writes and other tools | out of band | native, unless autopilot → out of band |
| **Guidance to the model** | `additionalContext` (pre and post); deny reason | `additionalContext`; deny reason becomes the tool result | `agent_message` on deny; `additional_context` on post hooks (so `guide` on an allowed action arrives with its result) | deny `reason`; `AfterTool` `additionalContext` (same: with the result) | deny reason; `postToolUse` `additionalContext` |
| **User-only message (`warn`)** | `systemMessage` | `systemMessage` | `user_message` | `systemMessage` | progress line |
| **Prompt hook (turn boundary)** | `UserPromptSubmit` (`prompt_id`) | `UserPromptSubmit` (`turn_id`) | `beforeSubmitPrompt` (`generation_id`) | `BeforeAgent` | `userPromptSubmitted` |
| **Post hook carries output** (session context) | yes (`tool_response`) | yes | `postToolUse`; `beforeReadFile` carries file content | yes (`AfterTool`) | yes |
| **Default timeout** | 600 s | 600 s | "platform default" (unverified) | 60 s (milliseconds in config) | 30 s |
| **Agent behavior when the hook fails** | fail open; `onFailure: "block"` opt-in | fail open; `onFailure: "block"` opt-in (0.173+) | fail open; `failClosed: true` opt-in; malformed JSON blocks | fail open on timeout and crash; a missing command blocks on POSIX; **no opt-in** | crash fails **closed**; timeout fails open |
| **Hook config reloads mid-session** | yes (watched) | on explicit refresh | yes (watched) | no (startup only) | at start (some `/settings` edits live) |
| **Who can switch helmlock off** | a project `.claude/settings.json` with `disableAllHooks` (inferred from precedence) | a trusted project's `[features] hooks = false`; any hook change needs the user's re-review | not documented | **any user or project layer, by hook name** (`hooksConfig.disabled`); all hooks skipped in untrusted folders | repo `disableAllHooks` (next launch) |
| **Managed, locked config** | managed settings + `allowManagedHooksOnly` | `requirements.toml` + `allow_managed_hooks_only` + `[features] hooks = true` | MDM `hooks.json` (lock unverified) | system settings (no hook lock); root-owned admin policy TOML is the only locked layer | root-owned `policy.d` + `allowManagedHooksOnly` |

**What this means for the design:**

- **One reply style per agent, chosen for robustness:** exit code 2 with a non-empty reason on stderr wherever JSON is ignored or ambiguous (Codex, Gemini, Cursor), and the documented JSON fields where they add something (Claude Code's `ask`, `additionalContext`, `systemMessage`; Copilot's `ask`). The block message is never empty.
- **Asking:** native for Claude Code, Copilot CLI, and Cursor shell/MCP; out of band for Codex, Gemini CLI and everything else. This exactly matches the definition of done: native in Claude Code, helmlock UI for an agent without a native prompt.
- **Each agent's fail-closed switch** (`onFailure: "block"`, `failClosed: true`) is set on pre-execution hooks **once the user switches any rule to `block`** (`install` and `policy set` keep it in step), so deleting or renaming the helmlock binary can't silently switch enforcement off. While only observing it stays off, because a broken or half-removed install would otherwise block every tool call. Gemini has no such switch; the docs say so, and `doctor` checks the binary more strictly there. (Decision D2.)
- **The internal budget is 2 s** for everything except an `ask` wait, so a slow hook decides before the agent's timeout makes it fail open (Copilot's default is 30 s; the TUI of Grok Build uses 5 s).
- **Codex hooks need the user's review** in Codex's `/hooks` screen after install, and again whenever the hook command changes (for example after the helmlock binary moves). `install` and `doctor` say so.
- **Gemini has two gaps to document:** hooks don't run in untrusted folders (even system hooks), and any settings layer can disable a hook by name. `doctor` checks both; self-protection blocks the agent from adding either.
- **Identify the real caller.** Several agents run hooks from *Claude Code's* settings files: Devin CLI reads `~/.claude/settings.json` by default, Cursor imports Claude files by default, and Copilot CLI reads a repository's `.claude/settings*.json`. So the "Claude Code" hook helmlock installs today may already receive other agents' payloads (with different tool names, such as Devin's `exec`). From C1, the hook identifies the caller from agent-specific environment variables and payload fields (`DEVIN_PROJECT_DIR`, `cursor_version`, …). If that agent has its own helmlock hook, the imported one exits at once; otherwise the call is recorded under the right agent, and enforced only if that agent's protocol is supported.
- **Cursor has become "Grok Build"** (xAI): `cursor.com/docs` redirects to `docs.grok.com/build`. The Agents Window keeps `.cursor/` paths and the hook format above. The terminal agent `cursor-agent` is now legacy, merged into a new `grok` CLI with a different hook system (PascalCase events, blocking only on `PreToolUse`, 5 s default timeout, fail open). Phase C supports the Agents Window; the `grok` CLI is a candidate for later (D3).
- **Gemini CLI** was replaced by "Antigravity CLI" for unpaid and Google One users on 2026-06-18; Gemini CLI itself is maintained (v0.71.0, 2026-11-24). Antigravity CLI wasn't researched; it is a candidate for later.

## Approvals (C3)

The signature feature. Both competitors can ask; neither tells the approver *why* the agent wants to do this. Gryph's approver sees the action and the rule; another tool's native prompt shows the rule's reason and never learns who answered.

### Channels, in order

1. **The agent's native prompt**, where it exists **and** the agent will really prompt. If the payload shows an auto-approve mode (for example Claude Code's `bypassPermissions`), a native "ask" could be answered by nobody, so helmlock uses channel 2 instead. The prompt text is the one-sentence "why" plus a replay link when `helmlock up` is running.
2. **Out of band, on this computer:** an **Approvals page** in the local UI (a live queue over SSE) and a **desktop notification** (macOS `osascript`, Linux `notify-send`, Windows toast through PowerShell; best effort, no new dependency). It needs `helmlock up` running; the notification says so when it isn't.
3. **Team** (C8): the team server's Approvals page and a Slack message linking to it.
4. **Otherwise fail closed**, with a message that says how to approve next time ("start `helmlock up`", or "this agent has no approval prompt; switch the rule to `block` or `warn`").

A rule can choose: `ask_via = "native" | "helmlock" | "team"` (default: native where available, otherwise helmlock).

### Waiting without breaking the agent

- The hook waits **inline** for up to `inline_wait` (default 60 s, always below the agent's hook timeout, which `install` sets).
- With no answer by then, it **denies** with a message to the model: "Approval requested (id `apr_…`). Tell the user what you need and why, then stop. If they approve, retry the same action." The request stays open for `request_ttl` (default 15 min).
- An approval that arrives later becomes a **grant** for that exact action, so the retry passes. Unanswered requests expire as **deny**.
- Identical pending requests from one session are collapsed into one, and pending requests per session are capped, so an agent can't flood the human (approval fatigue is an attack).

### What the approver sees

- **One sentence of "why"**, built only from helmlock's own facts, never from text the agent wrote: *"Sends the Stripe key (`STRIPE_KEY`) read from `.env` 20 s ago to `paste.example.test`, a domain first seen this session, after a page from `docs.example.test` was flagged as possible prompt injection (medium)."*
- The action (command, path or URL) as inert, truncated text; the rules that matched; the session, agent and project.
- **The causal chain** (A4) and a link to the replay moment. The chain needs the session in the store; with `helmlock up` running the spool arrives in about 0.3 s, and the page shows what's known until then.
- The grant scopes on offer.

### Grants

| Scope | Covers | Default |
|---|---|---|
| `once` | This call only. | yes |
| `session` | The same action key in this session. | |
| `window` | The same action key until a time (maximum 24 h, configurable lower). | |

- **The action key** is the normalized action: kind plus the normalized command, or tool plus target (path, URL host, MCP server and tool). The approver can widen it to "this rule for this target" (for example first contact with `api.example.test` for the session), never to a whole rule everywhere.
- Grants are MAC-protected files, listed in the UI and revocable. Self-protection rules can never be granted.

### The agent must never answer its own approval

Defense in layers. Each layer alone is bypassable by something; together they cover every path we know of, and the docs list what remains.

1. **Answers are MAC-signed** with an approval key (`keys/approval.key`) by the process that collected them: the `helmlock up` server, the team server, or `helmlock approve` at a terminal. The hook accepts nothing else.
2. **Self-protection** keeps the agent from reading the key, writing the approvals folder, and running `helmlock approve`, `helmlock up` or `helmlock server` (which would mint UI access).
3. **The local UI** is reachable only with the sign-in cookie. The token is printed to the terminal of `helmlock up` and handed to the browser; the agent never sees it.
4. **`helmlock approve <id>`** requires an interactive terminal, refuses `--yes`, and asks for the short code shown only in the UI and the notification. The code is never in anything the agent receives. It also walks its parent processes and refuses to run under a known agent process (best effort, as Gryph does).
5. **Answers record how they were given** (channel, OS or team user, time to answer), and an answer given within 2 s of display is flagged as suspicious.
6. **Team rules** can require a *different person* (C8).

**Stated limit:** an agent that drives the user's desktop or browser (computer use, a browser-automation MCP server) can click Approve like a person can. The UI refuses answers from browsers that report automation (`navigator.webdriver`), but that is a speed bump, not a boundary. Where that matters, use team approval by a different person.

### Recording answers

- Every request and every answer (approved, denied, expired, withdrawn) is a **signed receipt**: approval id, decision id, outcome, scope, who answered and how, when, and how long it took.
- **Native prompts:** the agent decides, not helmlock, so the outcome is recorded from what happens next: the post-tool event (approved) or the agent's denial signal or transcript record (denied). These receipts say **inferred** and name the answerer as "the user at the agent's prompt". Per-agent details are in the hook protocol table.

## Self-protection (C4)

Without it, any agent asked to "make the hook stop blocking me" can. It is compiled into the binary (`core::guard`), evaluated before every other rule, can't be disabled or exempted by any layer, stays on during `pause`, and fails closed.

### What is protected

| Asset | Write, delete, move, chmod, link | Read | Run |
|---|---|---|---|
| Data directory: database (+ WAL, SHM), keys, spool, state, approvals, grants, pause file, sinks config, team device token | block | block (database, keys, spool, state, approvals, device token) | |
| Policy: `rules.toml`, `policy.toml`, presets, last-known-good copy, `<repo>/.helmlock/` | block | allowed (transparency) | |
| Hook entries in each agent's settings (user, project and local files; see coverage table) | **edit simulation** (below) | allowed | |
| The `helmlock` binary each hook entry points to | block | allowed | |
| helmlock commands: `hook`, `approve`/`deny`, `pause`/`resume`, `install`/`uninstall`/`setup --remove`, `purge`, `policy set`/`preset`/`exempt`, `up`, `server`, `export --no-redact`, `doctor --fix` | | | block |
| helmlock processes (`helmlock up`, the team server) | `kill`, `pkill`, `killall`, `taskkill`, `Stop-Process` aimed at them: block | | |

Read-only commands stay available to agents: `--version`, `search`, `verify`, `doctor`, `policy test`, `policy simulate`, `coverage`, `discover`, `demo` (which uses its own throwaway folder).

**Hook-entry edit simulation.** Blocking every edit to `~/.claude/settings.json` would break agents that legitimately adjust permissions. For structured edit tools (Write, Edit, MultiEdit and equivalents), the hook computes the file as it would be after the edit, parses it, and allows the edit only if every helmlock entry survives unchanged and no global switch-off appears (`disableAllHooks`, a hooks-disabled flag, or environment overrides like `HELMLOCK_*` in the agent's `env`). Shell commands that write these files (`sed -i`, redirection, `tee`, `mv`, `cp`, `jq … >`) can't be simulated, so they are blocked.

### Seeing through commands

The existing lexer already splits pipelines, subshells and `$(…)`, and strips `sudo`, `env`, `nohup` and similar wrappers. C4 extends it, with a hard budget (8 levels of nesting, 4096 commands, 50 ms):

- **POSIX:** `bash|sh|zsh|dash|ksh|fish -c …`, `eval`, `exec`, `command`, `builtin`, `env -S`, `su -c`, `doas`, `script -c`, `busybox <applet>`, `xargs`, `find -exec|-execdir|-ok`, `parallel`, `watch`, here-documents and here-strings fed to a shell, `… | sh`, and inline base64 (`echo … | base64 -d | sh`) decoded and analyzed.
- **Interpreter one-liners:** `python -c`, `node -e`, `perl -e`, `ruby -e`, `osascript -e`: their code string is scanned for protected paths next to a mutating call (heuristic, labeled as such).
- **PowerShell:** `powershell|pwsh -Command|-c`, **`-EncodedCommand`** (base64 UTF-16LE, decoded), `Invoke-Expression`/`iex`, `Invoke-Command -ScriptBlock`, `& { … }`, `Start-Process`, `Start-Job`, and the aliases of the item cmdlets (`ri`, `del`, `erase`, `rd`, `mi`, `cpi`, `sc`, `ac`, `clc`, `ni`, `rni`), plus `icacls`, `takeown`, `attrib`.
- **cmd.exe:** `cmd /c|/k`, `del`, `erase`, `rd /s`, `rmdir`, `move`, `ren`, `copy`, `type`.
- **Past the budget, or an encoding we can't decode,** the analysis is *incomplete*: path conditions are **unknown**, which rules at `ask` or `block` (and self-protection) treat as matched **if** the raw text mentions anything protected (the data directory or its parent names, `helmlock`, an agent settings file name). Otherwise the command runs and is flagged. This follows Gryph's "past the budget, assume the worst", narrowed so that odd but harmless commands aren't blocked.

### Path forms

Every operand is normalized before comparison:

- `~`, `$HOME`, `${HOME}`, `$XDG_*`, `%USERPROFILE%`, `%LOCALAPPDATA%`, `%APPDATA%`, `$env:LOCALAPPDATA`, `${env:…}` expanded from the hook's environment; relative paths resolved against the call's working directory; `.` and `..` collapsed.
- **Windows:** both separators; `\\?\`, `\\.\`, `\\?\UNC\` and `\\localhost\c$\` forms; drive-letter and component case; trailing dots and spaces; `:stream` suffixes (alternate data streams); 8.3 short names and junctions resolved by canonicalizing the existing prefix.
- **macOS:** case-insensitive comparison, `/private/var` ↔ `/var`, `/private/tmp` ↔ `/tmp`.
- **Links:** symlinks and junctions in the existing prefix are resolved. Creating a link whose *target* is protected (`ln -s`, `mklink`, `New-Item -ItemType SymbolicLink|Junction`) is blocked, so a link can't be used to delete through.
- **Globs** (`*`, `?`, `[…]`) are matched against the protected paths, so `rm -rf ~/.local/share/glass*` is caught without expanding anything.
- **Ancestors:** a recursive delete or a move of any ancestor of a protected path (`rm -rf ~/.local`) is caught.
- **The data directory can't be redirected by the agent:** `install` writes the absolute data directory into the hook command (`helmlock hook --agent … --data-dir …`), so an `env` entry in a project's agent settings can't point the hook at a permissive policy.

### Hook integrity

- **`helmlock doctor`** reports, per agent and per settings layer: helmlock's entries present for every event the agent supports, pointing at this binary (which exists and has the expected version), synchronous where they must be, with the timeout set; no global switch-off in *any* layer (a project file can disable user hooks in some agents); and managed mode status. **`doctor --fix`** repairs, with a backup. Repair is never automatic for user installs.
- **`helmlock up` watches the agents' settings files.** A helmlock entry that disappears, or a switch-off that appears, raises an `integrity.hook_removed` event and a high-severity finding, which reaches the SIEM.
- **Enforcement gaps from transcripts (differentiator).** helmlock reads every agent's transcript anyway. While hooks are installed (install times are recorded), every tool call in a transcript should have a pre-execution receipt. A call without one is an `integrity.enforcement_gap` finding on that exact event; a whole session without hook traffic is an `unhooked_session`. Gryph's equivalent is a process census ("a live agent with no hook calls for 10 minutes"); this is per tool call, with the replay one click away.

### Managed mode (designed in C4, built in C8)

For MDM deployments where a developer, and therefore an agent running as the developer, must not be able to remove helmlock:

- Hook entries go into each agent's **managed settings**, which users and projects can't override (the per-agent mechanisms are in the coverage table; Cursor's enterprise hooks can also be marked fail-closed).
- **Policy** goes into a root-owned directory (`/Library/Application Support/helmlock`, `/etc/helmlock`, `C:\ProgramData\helmlock`), checked for root ownership along the whole path. The org floor (C8) is cached there.
- **The binary** is installed to a root-owned path.
- **Approvals** can require a team approver, so the developer can't approve their own agent's actions.
- **Not in Phase C:** a root-owned decision service holding keys outside the user's reach (Gryph's supervisor). The data directory stays user-owned, so a same-user process can still tamper with local records; the team server's per-device chain checks and checkpoint anchoring (C8) make that detectable after the fact.

### What self-protection can't stop (stated in the docs)

| Tier | Who | Phase C outcome |
|---|---|---|
| A | The agent, through tools the hook sees | **Prevented** on pre-execution hooks, within the parser's reach. |
| B | Same-user processes outside the hook path: a script the agent wrote and ran through an allowed command, a background process, a second agent without hooks, the user's own shell | **Detected at best:** settings watcher, enforcement-gap findings, MAC and spool checks, ledger `verify`, team-server chain checks. |
| C | Root or an administrator | Nothing on the machine. Off-machine evidence (team server, checkpoint anchoring) shows *that* history stopped, not what happened. |
| D | Kernel, firmware | Nothing. |

A **bypass catalog** (in the style of Gryph's) lists each known technique, which tier it belongs to, and whether helmlock prevents, detects or misses it, with a test for every "prevents" and "detects".

## Install, coverage and discovery (C5)

### `helmlock install` / `uninstall`

- `helmlock install [--agent claude-code|codex|cursor|gemini|copilot|all] [--scope user|project] [--dry-run]` installs, for each agent, every hook that agent has for **pre-execution, post-execution, prompt submit and session start/end**, with:
  - the absolute binary path and data directory in the command (`helmlock hook --agent <a> --data-dir <dir>`);
  - pre-execution hooks synchronous, with the agent's fail-closed switch where D2 says so and a timeout above helmlock's own budget;
  - the agent's managed location with `--managed` (C8), otherwise the user location.
- Same guarantees as today's `setup claude-code`: only helmlock's own entries change; a timestamped backup is taken first; writes are atomic; invalid files are refused; re-running is a no-op; `--dry-run` prints the exact diff. Old `setup claude-code` entries, and entries written under the project's earlier names, are recognized and upgraded (`docs/RENAMING.md`). `setup claude-code` stays as an alias.
- `helmlock uninstall [--agent …] [--restore-backup]` removes only helmlock's entries. `--restore-backup` restores the backup taken at install, **only if** the file hasn't changed since; otherwise it refuses and shows the diff.
- **Agent-specific steps are printed**, not hidden: "open `/hooks` in Codex and trust the helmlock hook"; "Gemini runs no hooks in untrusted folders".
- Install times and versions are recorded (for enforcement-gap detection, C4).

### Coverage table, generated from code

- Each protocol adapter declares its coverage as data: events installed, which tools each pre-execution hook sees, block, native ask, guidance channel, post output, fail behavior and switch, default timeout, managed mechanism, known gaps, and the date it was verified.
- `helmlock coverage [--markdown|--json]` prints it. `docs/enforcement-coverage.md` is generated from it, and a test fails if the doc and the code disagree, so the docs can't drift.
- The UI shows the same table under "Agents", with per-machine status from `doctor`.

### New agents: depth over breadth

An agent is added only if **replay, findings and enforcement** all work. Research verdicts (D3):

| Candidate | Enforcement | Replay | Verdict |
|---|---|---|---|
| **GitHub Copilot CLI** | Strongest of the candidates: deny, native ask, argument rewrite, crash fails closed, root-owned policy hooks | `~/.copilot/session-state/<id>/events.jsonl`; no published schema, but the Copilot SDK ships generated event types | **Add in C5** (verify MCP coverage and the event log against synthetic captures first) |
| **OpenCode 2.x** | Block and native ask, but only from a **TypeScript plugin** running inside OpenCode, with no hook timeout; a plugin that fails to load enforces nothing | SQLite with an open-source schema; `opencode session export` | **Defer**: it needs a maintained TS plugin on a plugin API that is three months old |
| **Devin CLI** (also Devin Desktop's agent) | Block works; **no native ask** from hooks | SQLite, closed source, undocumented schema | **Defer**; but handle Devin payloads arriving through Claude Code's settings (C1) |
| **Windsurf** | Became Devin Desktop on 2026-06-02; its Cascade agent and hook format were removed on 2026-09-08 | — | **Not feasible** as a separate agent; follows Devin |
| **Grok Build CLI** (`grok`, successor of `cursor-agent`) | Blocks only on `PreToolUse`; 5 s default timeout; fail open | Not researched | **Later**, after a research pass |
| **Antigravity CLI** (Gemini CLI's successor for free tiers) | Not researched | Not researched | **Later**, after a research pass |

### `helmlock discover`: shadow AI

- Lists, read-only and without network access:
  - **agents installed** (binaries on `PATH`, app bundles, config directories, editor extension folders: Claude Code, Codex, Cursor/Grok Build, Gemini, Copilot, Devin, OpenCode, Antigravity, Aider, Cline, Roo, Continue, Goose, Amp, …);
  - **agents running** right now (a process list), so "running without helmlock hooks" is visible;
  - **MCP servers configured** in each agent's config (and in shared files like `.mcp.json`), with whether helmlock has ever seen them used;
  - **helmlock hook status** per agent and settings layer.
- Flags: an installed or running agent without helmlock hooks; hooks present but disabled by another layer; MCP servers configured but never seen (inventory, A7).
- `--json` for scripts; the team server can collect `discover` reports at sync (C8), giving a fleet view of unmanaged agents.

## Policy simulator (C6)

### `helmlock policy test`: one action

```
helmlock policy test --agent claude-code --tool Bash --input '{"command":"cat ~/.ssh/id_rsa"}'
helmlock policy test --payload captured-hook.json [--session <id>]   # use that session's recorded context
```

It prints the decision, every matched rule with its layer, the context facts used, the "why" sentence, and the **exact reply the agent would receive**. Exit codes are stable for scripts and CI: 0 allow, 10 warn or guide, 20 ask, 30 block. It is built in C1, because it's the main tool for testing C1–C4.

### `helmlock policy simulate`: the recorded history

- Replays the stored history in time order, per session, through a candidate policy (`--policy file.toml`, `--preset strict`, or `--set rule=decision`), rebuilding session context with **the same fold code the hook uses**.
- **Parity by construction:** the hook turns spool payloads into normalized events with the existing adapters *before* folding, and the simulator folds stored normalized events. A property test checks that both produce identical decisions on the same synthetic sessions.
- Output per rule: how many past actions it would have **warned, guided, asked about or blocked**, in how many sessions and projects, with links to each one in the replay. `--json` for CI.
- **Honest limit:** it counts decisions on what actually happened. After a real block the agent would have done something else, so the counts describe exposure, not a prediction.

### In the UI

- Each rule's page (Risk feed → rule) shows "**If set to block:** would have blocked 12 actions in 5 sessions in the last 30 days", per decision, with the list of actions.
- The UI **doesn't change policy.** It shows the exact `rules.toml` snippet and the command (`helmlock policy set secret-read.ssh block`) to run in a terminal. A policy-writing endpoint is something an agent driving the browser could use, and loosening policy should take a deliberate step. (Decision D11.)
- Presets show their simulation before `helmlock policy preset <name>` writes anything.

## SIEM integration (C7)

### Delivery: off the hook path, durable, at least once

- **Sinks read the store, never the hook.** A dispatcher keeps a cursor per sink over the store (decisions, approvals, findings, integrity events, and optionally actions), batches, sends, and advances the cursor only on success. A slow or dead sink can't delay a hook decision, by construction, and a test proves it. This fixes a weakness of other tools, whose generic sinks run synchronously inside the hook with no retry.
- **Where it runs:** in `helmlock up` on a laptop (plus `helmlock sinks flush` for machines that don't keep `up` running), and in `helmlock server` for teams. In team mode the **server** sends, so credentials stay in one place and events aren't duplicated; laptops send only if configured to.
- **At least once,** with the helmlock event id as the idempotency key at every destination (Elastic `_id` with `create`, Splunk `dedup`, Sentinel `EventOriginalUid`). Retries use exponential backoff with jitter and honor `Retry-After`. Responses are classified per destination (research §4): configuration errors (bad token, wrong index or DCR) **pause** the sink and show it in the UI and `doctor`, instead of retrying forever; payload errors split the batch to isolate the bad event, which is quarantined.
- **Bounded backlog:** past a configurable size or age, the oldest events are dropped and an `integrity.sink_backlog_dropped` event records how many.
- **Batching by bytes,** per destination: Sentinel at most 1 MB per call, Splunk 1 MB by default (Splunk Cloud's limit is undocumented), Elastic about 5 MB, flushed at least every 5 s. Fields are capped at 32 KB with a truncation flag.

### Configuration: one file, secrets from the environment

```toml
# <data dir>/sinks.toml  (or the team server's org settings)
[[sink]]
id = "splunk"
kind = "splunk_hec"            # splunk_hec | sentinel | elastic | datadog | syslog |
                               # ocsf_file | ocsf_http | s3 | otlp | webhook
url = "https://http-inputs-acme.splunkcloud.com:443/services/collector/event"
token_env = "HELMLOCK_SPLUNK_TOKEN"   # secrets only by environment variable name
events = ["finding", "decision", "approval", "integrity"]   # "action" is opt-in (volume)
min_severity = "low"
fingerprints = "omit"          # omit (default) | rekey (HMAC with a per-sink key)
```

`helmlock sinks test <id>` sends one synthetic event and reports exactly what the destination answered.

### Event types and the canonical security event

| Type | When | Volume |
|---|---|---|
| `action` | every tool call (opt-in) | high |
| `finding` | a rule matched (any decision, any phase) | medium |
| `decision` | a hook decision above `observe`, including **blocked and asked** actions | low |
| `approval` | requested, approved, denied, expired | low |
| `integrity` | ledger break, hook removed, enforcement gap, self-protection triggered, context reset, policy fallback, pause/resume, sink backlog dropped | rare |

One internal **canonical security event** (`schemas/security-event.v1.json`, documented in `docs/siem.md`) feeds every encoder. Every `finding` and `decision` event carries:

- `trace_id`, `span_id` (OpenTelemetry-compatible, as today), session, agent, device, user (team mode), project;
- the rule (id, title, version) and its **control tags**;
- the decision, phase, and `enforced` (**detected, not prevented** is explicit);
- **the one-sentence "why"** from the causal chain, plus up to five chain steps (relation, kind, short redacted summary, time);
- **a deep link** to the replay moment: the team server's public URL when there is one; otherwise a `127.0.0.1` link marked local-only (useless to a SOC, so the docs recommend the team server for SIEM use).

### Redaction applies to everything sent

- Only redacted previews leave; never tool output, prompts or raw records, unless a sink explicitly opts into prompts (off by default; documented).
- **Secret values never leave.** Fingerprints are omitted by default or **re-keyed per destination** (`HMAC(sink key, fingerprint)`), so two destinations, or two orgs, can't join on them.
- Command lines and URLs go through redaction; `url.password`-style fields are never filled. Usernames can be pseudonymized (an HMAC with a per-install key).
- Every format is escaped for its destination (CEF header and extension rules, syslog structured-data rules, Slack text as today).

### Destinations and formats

| Destination | Transport and auth | Format (research §4–§5) |
|---|---|---|
| **Splunk HEC** | `POST /services/collector/event`, `Authorization: Splunk <token>` | JSON envelope; sourcetypes `helmlock:agent:action`, `helmlock:agent:finding`, `helmlock:agent:audit`; CIM-style field names (Endpoint.Processes, Endpoint.Filesystem, Web, Alerts) via a `TA-helmlock` add-on |
| **Microsoft Sentinel** | Logs Ingestion API through a `kind: Direct` DCR (no DCE needed on public networks), Entra client credentials | **ASIM Agent Event 1.0.0** (GA) into `ASimAgentEventLogs` for actions, **Alert Event** for findings, **Audit Event** for decisions, approvals and integrity; optional fan-out to Process, File and WebSession tables; fallback `Helmlock_CL` with parsers. A Bicep/ARM template creates the DCR. |
| **Elastic** | `_bulk` with `create` into `logs-helmlock.{action,finding,audit}-<namespace>`, `Authorization: ApiKey` | ECS 9.5 (`process.*`, `file.*`, `url.*`, `rule.*`, `threat.*`, `gen_ai.*` beta); findings `event.kind: alert`; per-item error handling |
| **Datadog** | Logs intake v2 per site, `DD-API-KEY`; at most 5 MB and 1000 entries per request, 1 MB per log | JSON with `ddsource: helmlock`, `service`, `ddtags`, `status` from severity. **Datadog rejects logs older than 18 hours**, so a laptop backlog older than that is sent with its arrival time and the real time as an attribute, or routed to the S3 archive (configurable). |
| **syslog** | RFC 5424 over **TLS on 6514** (RFC 5425/9662) with octet counting by default; plain TCP and UDP only by explicit choice (UDP is lossy and spoofable) | RFC 5424 with the registered `origin` and `meta` elements and JSON in the message; a custom `helmlock@<PEN>` element once the maintainer registers an IANA enterprise number. Or **`CEF:0`** in the message (the only version QRadar accepts; spec revision 27): the command goes in `cs1` with a label, since CEF has no command field; header and extension escaping per the spec. |
| **OCSF** | NDJSON file (rotated) or HTTP POST | **OCSF 1.10** by default, **1.8** selectable (D13): actions as Process (1007), File System (1001), HTTP (4002) or API (6003) Activity with the `ai_operation` profile; decisions as the `security_control` profile on the action's own event (`action_id`, `disposition_id`: Allowed, Blocked, Delayed for asks, Approved, Rejected); findings as Detection Finding (2004); integrity as Detection Finding plus Event Log or Application Lifecycle activity. Ed25519 receipts as `record_integrity` attestations (algorithm "Other", which OCSF lacks). |
| **S3-compatible** | existing SigV4 client | time-partitioned NDJSON.gz (`helmlock/<type>/dt=YYYY-MM-DD/hour=HH/…`), canonical or OCSF. **Not** Amazon Security Lake in Phase C: it needs Parquet and OCSF ≤ 1.3 (D13). |
| **OTLP logs** | reuse B6 | log records with the event name in the record's `EventName` field, trace and span ids, event and observed times; `security_rule.*` for the rule (the only security convention OpenTelemetry has); GenAI attributes where they fit (all still "Development"); `helmlock.*` for decisions and approvals |
| **Webhook** | reuse B6 | canonical JSON as `{type, timestamp, data}`; adds **Standard Webhooks** headers (`webhook-id` = event id, `webhook-timestamp`, `webhook-signature` over `id.timestamp.body`) next to today's `x-helmlock-signature`, which stays for one release; pending deliveries persisted, longer backoff, `410` disables |

### Detection content pack (differentiator)

`content/` in the repository, versioned on its own (`content/VERSION`, changelog), Apache-2.0:

- **Sigma rules** (spec v2.1, `logsource: product: helmlock`, `service: <agent>`), the source of truth. Our own rules, `license: Apache-2.0`; nothing copied from SigmaHQ (DRL) or Elastic (Elastic License v2). First set:
  - secret sent to an unexpected destination after injection-flagged input;
  - secret read then network send in one session;
  - self-protection triggered; hook removed; enforcement gap; ledger break;
  - repeated blocks or denied approvals in one session (a correlation rule: an agent probing the policy);
  - first contact with a domain right after reading a secret;
  - approvals answered suspiciously fast;
  - canary file read (C9).
- **Generated per SIEM** with pySigma backends and our field-mapping pipelines (pinned, CI only, D9): Splunk `savedsearches.conf` in `TA-helmlock`, Sentinel scheduled analytics rules (ARM/Bicep, plus YAML for a future Content Hub solution), Elastic detection rules (NDJSON for `POST /api/detection_engine/rules/_import`).
- **Sample dashboards:** a Splunk dashboard, a Sentinel workbook, a Kibana dashboard: decisions over time, top blocked rules, approvals and response times, integrity events, enforcement coverage per device.
- **Tested against synthetic events:** every rule has positive and negative fixtures (canonical events and their per-SIEM encodings); CI runs `sigma check` and `sigma match` and fails if a rule misses a positive or fires on a negative; generated queries are regenerated and diffed. One manual run per real SIEM is documented.

## Team and managed policy (C8)

### Signed policy distribution

- Admins publish org policy (TOML, same format) with `helmlock server policy push --org acme policy.toml` or in the team UI. The server signs each version with a **per-org policy key** (Ed25519, wrapped by the master key like the org data key).
- Laptops fetch it at sync, verify the signature against the key **pinned at `helmlock login`** (its fingerprint is shown to the user), and cache it in the data directory. A bad signature keeps the last good version and raises an integrity event.
- The hook loads it as the **org floor** layer. Receipts record the org policy version.
- Org-only settings: `exemptable = false` per rule, `allow_pause`, `ask_via = "team"`, required approver roles, and minimum agent coverage (for example "Copilot CLI must have helmlock hooks").

### Exemptions

`helmlock exempt request --rule secret-read.env-file --scope project --for 7d --reason "…"` creates a request; an admin grants or denies it in the team UI; grants ship in the next signed bundle with their expiry; every event they affect carries the exemption id. Other tools keep this workflow in a proprietary console; here it is free.

### Team approvals

- With `ask_via = "team"`, the hook sends the approval request (the "why", the redacted chain summary, the action) to the team server with the device token, and waits for the answer within `inline_wait`, then falls back to the pending-request pattern.
- The server shows it on an **Approvals** page (approvers by role) and posts a **Slack message with a link** to it (escaped, as for alerts). Interactive Slack buttons need an inbound Slack endpoint with request signing; that is a later option (D16).
- The server enforces **a different person** when the rule requires it, signs the answer with its own key (pinned at login), and the laptop verifies it before writing the approval receipt.
- **Free**, like the rest of the team server (D7).

### Decisions and anchoring

- Decisions, approvals and integrity events sync to the server (redacted, idempotent, owned, like findings), so the team overview shows blocked actions, pending approvals and coverage per device.
- **Checkpoint anchoring:** each device registers its checkpoint public key at login; the server verifies signed checkpoints at sync and keeps the latest signed head per device. This closes the limit B4 stated (a device could withhold its newest records unnoticed) for everything up to the last sync, and it addresses the tail truncation both competitors say they can't detect locally.

### Managed install for MDM

- `helmlock install --managed` (root or administrator) writes:
  - each agent's managed configuration (Claude Code `managed-settings.d` drop-in, optionally with `allowManagedHooksOnly`; Codex `requirements.toml` with managed hooks, `allow_managed_hooks_only` and `[features] hooks = true`; Cursor's MDM `hooks.json` with `failClosed`; Copilot `policy.d`; Gemini system settings, with its documented limit that users can disable hooks by name);
  - `/etc/helmlock/managed.toml` (or the macOS and Windows equivalents): team server URL, org, pinned policy key, `allow_pause`;
  - the binary, to a root-owned path.
- `doctor --managed` checks root ownership along each path.
- **Docs** for Jamf and Kandji (macOS), Intune (Windows) and a shell script (Linux), with sample profiles. Installer packages for MDM (pkg, MSI) come from the release workflow where cargo-dist supports them (to be checked in C8b); the maintainer **publishes**.
- Fleet discovery: laptops can include their `discover` report at sync, so the team sees agents without hooks across the org.

## Evidence, canaries and AARM conformance (C9)

### Signed evidence bundle and standalone verifier

- `helmlock evidence export --session <id> | --from <time> --to <time> [-o evidence.json]` produces **one signed JSON file** (no archive format, so no new dependency, and the HTML verifier reads it directly) containing:
  - a manifest: version, time range, device, agents, counts, and the SHA-256 of every section, in JCS, **signed** with Ed25519;
  - the ledger records in the range and the checkpoints that cover them;
  - every receipt (decisions, approvals, integrity);
  - the policy snapshots the receipts point to;
  - redacted events for context;
  - public keys (device key; the server's key and anchored heads when the team server has them).
- The team server exports the same for an org, a user or a project.
- **`helmlock-verify`**: a small standalone binary in its own crate (`crates/verify`) with only `sha2`, `ed25519-dalek` and `serde_json`, plus the JCS and chain code shared with `core`, built for every OS by the release workflow. It needs no helmlock install.
- **`verify.html`**: an offline page (self-contained, hash-pinned CSP like the HTML export) that checks a bundle with the browser's WebCrypto (Ed25519, SHA-256). Nothing is uploaded.
- The format is specified in `docs/evidence-format.md`, so anyone can write a third verifier.

### Canary files

- `helmlock canary add [--kind aws|env|ssh|npm] [--path …]` writes an optional honeytoken credential file: realistic format, **not a real credential**, generated at run time and never committed, marked as a canary inside the file, and registered in the data directory.
- Reading it raises a **critical** `canary.read` finding (blockable like any rule). Its values are fingerprinted, so sending them anywhere is a confirmed exfiltration (`canary.sent`).
- No phone-home: unlike hosted canary tokens, detection is local only (helmlock's local-first promise).

### AARM conformance (`docs/aarm.md`)

- A table of every AARM requirement (R1–R9, split into the 56 normative statements; research §3) mapped to the helmlock component and the test that shows it, with a status: **met**, **partial**, **not met** or **not applicable**, and why. A test keeps the table in sync with the requirement list and the named tests.
- Expected outcome, stated plainly up front:
  - **Met or mostly met:** pre-execution interception and blocking where the agent's hook supports it (R1); session context, hash-chained (R2); evaluation of action plus context (R3.7); step-up with timeouts that deny (R4.1–R4.4); signed receipts with offline verification (R5, within the identity helmlock can know); telemetry export in standard schemas (R8).
  - **Partial:** R1.3 "no fail-open mode" (the agents fail open by default; the fail-closed switch exists for four of five agents, not Gemini); R4 MODIFY and DEFER (no input rewriting in Phase C; the pending-request pattern is close to DEFER); R6 identity validation (strong in team mode, weak locally).
  - **Not met:** R7 semantic intent drift (needs an embedding model; out of scope for a local-first tool); R9 just-in-time credentials (helmlock doesn't issue credentials).
- **Wording:** never "AARM-compliant" or "AARM-conformant"; those claims require the AARM working group's review, production customers and a certification. The doc is a **partial self-assessment**, as the specification allows. It records which text it maps against (the arXiv paper and aarm.dev word several requirements differently).

## Data model changes

### Spool (the hook's write side)

Spool lines gain a `type`; v1 lines (bare hook payloads) stay valid:

| `type` | Written by | Content |
|---|---|---|
| `hook` | every hook call | the agent's payload, as today, plus the identified agent |
| `decision` | pre/post/prompt hooks above the fast path | the receipt (above) |
| `approval` | the approval collector (`up`, team server, `helmlock approve`) | request, answer, grant, signed |
| `integrity` | hook, `up`, `doctor` | hook removed, self-protection triggered, context reset, policy fallback, pause/resume, enforcement gap |

The spool file name gains the agent (`spool/<agent>-<session>.jsonl`), since sessions of different agents can share id formats. The importer reads both names.

### SQLite (migration 0010)

| Table | Purpose |
|---|---|
| `decisions` | One row per receipt: id, event id (linked by the agent's call id; nullable until linked), session, agent, phase, decision, `enforced`, matched rules and layers, message, guidance, "why", context facts, fail mode, paused, policy fingerprint, latency, receipt hash and signature. |
| `approvals` | Request and outcome: id, decision id, channel, status (`pending`, `approved`, `denied`, `expired`, `withdrawn`), scope requested and granted, "why", answered by and via, times, signature. |
| `grants` | Scope, rule ids, action key, session, expiry, uses, approval id. |
| `integrity_events` | Kind, agent, session, details, severity, time. |
| `hook_installs` | Agent, scope, settings path, binary path and version, events, installed and removed times (for gap detection). |
| `policy_snapshots` | Policy fingerprint → the compiled policy text as a blob, so every receipt points at exactly what was enforced. |
| `sink_cursors` | Per sink: cursor, last success, last error, backlog (C7). |
| `canaries` | Canary files (C9). |

- Every new table is covered by the ledger through its receipt (receipts are chained; tables are views of them, rebuildable from the ledger and blobs).
- **API:** events gain an optional `decision` summary (verdict, enforced, receipt id); new endpoints for decisions, approvals (list, answer), integrity events, coverage, simulation. All local endpoints stay GET-only except **answering an approval**, which follows the team server's rule for state-changing requests: same-origin JSON, `Origin` check, plus a per-request token the page received with the approval.
- **Postgres** (team): the same tables in each org schema, synced like findings (redacted, idempotent, owned), and in the control plane: `org_policies` (signed bundles, versions), `approval_requests` and `approval_answers` (team queue), `exemptions`, and sinks as extended destinations.
- **Event schema:** additive only (v2 + optional `decision`); `docs/event-schema.md` and `event.v2.json` are updated.

### Data directory

```
<data dir>/
  rules.toml, policy.toml           user policy (protected)
  policy.lkg.toml                   last-known-good compiled policy
  pause.json                        MAC-protected, with expiry
  sinks.toml                        SIEM destinations (C7); secrets only as env var names
  keys/state.key, keys/approval.key MAC keys (protected, owner-only)
  spool/<agent>-<session>.jsonl     append-only source of truth
  state/<agent>-<session>.json      session context (MAC)
  approvals/pending/, approvals/answers/, grants/
  server.json                       port of the running `helmlock up`, for approval links
```

## Latency budget

**Target: p99 under 30 ms** for a typical shell command, measured as the wall time of the `helmlock hook` process when spawned directly with a realistic payload (the agent's own spawn overhead, such as running the hook through Git Bash on Windows, is outside helmlock's control and reported separately).

| Step | Budget (p99) | How |
|---|---|---|
| Process start | 3 ms | One static binary; nothing initialized until needed (no async runtime, no TLS). |
| Read stdin, parse JSON | 1 ms | Existing reader. |
| Spool append | 1 ms | Existing locked append. |
| Load and compile policy | 8 ms | Built-in rules pre-parsed at build time; regexes compiled lazily, only for rules whose kind and tool prefilter matches this event. If it's still too slow, a compiled-policy cache keyed by fingerprint. |
| Self-protection | 2 ms | Path normalization and command unwrapping, with its own 50 ms hard cap (past it: incomplete, see C4). |
| Session context | 6 ms | Read and MAC-check the state, fold new spool lines; the detector runs only on new outputs (capped at 1 MiB per output, beyond that the excess is reported as unscanned). |
| Cross-session lookups | 3 ms | Read-only SQLite, two indexed lookups, only when a context rule needs them. |
| Receipt, signature, reply | 1 ms | Ed25519 signing only for `ask`, `block` and answers. |
| **Total** | **< 30 ms** | Typical expected around 10 ms. |

- **The fast path** (no rule above `observe` could apply, no self-protection match) skips everything after the spool append: target under 10 ms.
- **Benchmark:** a `bench-hook` harness (dev tool, no new dependency) spawns the real binary thousands of times per scenario (fast path; every built-in rule at `block`; provenance rules with a long session context; PowerShell commands) and reports p50, p95 and p99 per OS. CI runs it on Linux, macOS and Windows on every push to `main`; numbers are published in `docs/enforcement.md`, and CI fails on a regression of more than 25% or a p99 over 60 ms (shared runners are noisy, so the hard gate is looser than the target).
- **Windows** process creation is slower than on macOS or Linux; the same 30 ms target applies, and if it can't be met the measured number is published honestly (D10).

## Threat model updates

`docs/threat-model.md` gains a section for Phase C (in C4). New attacker: **the agent itself**, or content steering it, trying to get an action past the policy or switch helmlock off.

| Attack | Mitigation | Residual risk (stated) |
|---|---|---|
| Rephrase a blocked command (wrappers, encodings, variables, globs, Windows path forms) | Command unwrapping and path normalization (C4); incomplete analysis is unknown, and unknown counts as matched for `ask`/`block` when the text mentions protected things | Arbitrary obfuscation and anything built at runtime |
| Do it through something the hook doesn't see (a script it wrote, a build step, an allowed program, an MCP server's own actions, `@`-mentioned files) | Write-time scanning of files the agent writes for protected paths and helmlock commands (heuristic); transcript-based enforcement-gap findings; post-hoc findings | **Not prevented** (tier B). Documented per agent in the coverage table. |
| Switch helmlock off (edit hook config, `disableAllHooks`, delete or replace the binary, kill `helmlock up`, redirect the data directory) | Self-protection, edit simulation, pinned data directory in the hook command, agents' fail-closed switches, settings watcher, `doctor`, Claude Code's `ConfigChange` hook to refuse reloads that drop helmlock | Same-user processes outside the hook path, root |
| Answer its own approval | MAC'd answers, out-of-band code, terminal-only CLI with process-tree check, UI behind the cookie, protected keys (C3) | An agent driving the desktop or browser |
| Reset session context to evade provenance rules | Spool as source of truth, MAC'd state, shrink detection, unknown = matched for `ask`/`block` | Same-user processes rewriting both spool and state consistently |
| Make the hook time out so the agent fails open | Internal 2 s budget, fail-closed switches, size caps, past-budget = incomplete | Agents without a fail-closed switch (Gemini) if the process is killed |
| Approval fatigue (flood of asks) | Collapsed duplicates, per-session cap, "why" built only from helmlock's facts | A human approving without reading |
| Hostile text in approval prompts, Slack and SIEM | Content is inert everywhere (existing rules), truncated, escaped per destination (Slack, CEF, syslog) | — |
| Forge hook payloads (`helmlock hook` run by the agent) | Self-protection blocks running `helmlock hook`; caller identification | A same-user script feeding fake events |
| Policy downgrade through a project file in the repo | Strictest-wins layering; project files can only tighten; protected from agent edits | — |

## Test strategy

All fixtures are synthetic. Agent payloads are written from the documented schemas and then checked against synthetic sessions captured from the real agents during C1 (the captures themselves are never committed).

- **Policy core (unit):** decision precedence; layer merging (strictest wins, exemptions, `exemptable = false`); `[decisions]` overrides; post-phase `ask`/`block` refused at load; message and guidance composition; every built-in rule has a message and guidance.
- **Protocol adapters (golden):** for each agent and event, payload in → exact stdout, stderr and exit code out, for every decision, including the edge cases from research (Codex's empty-reason fail-open, Gemini's ask downgrade, Cursor's ask-only-on-shell-and-MCP). Caller identification for Devin, Cursor and Copilot payloads arriving through Claude settings.
- **End to end (real binary):** a test agent harness spawns `helmlock hook` exactly as each agent would and checks: `cat ~/.ssh/id_rsa` blocked with `secret-read.ssh` at `block`, allowed and flagged at `observe`, for all four agents; fail modes (panic, broken policy, overrun budget) per decision type.
- **Self-protection corpus:** several hundred table-driven cases, POSIX, PowerShell and cmd, every wrapper and path form from C4, with the expected verdict. **Windows-only tests** run on the Windows CI runner (short names, junctions, `\\?\` paths, ADS). Every entry of the bypass catalog marked "prevented" or "detected" has a test.
- **Session context:** MAC tampering, deleted state (rebuilt), truncated or replaced spool (integrity event, unknown), concurrent hooks (8 threads appending and folding), long sessions (fold time stays bounded).
- **Approvals:** native outcome inference; out-of-band flow with a simulated user; timeouts deny; each grant scope; forged answers (no MAC, wrong key, wrong code, replayed answer) refused; `helmlock approve` without a TTY refused.
- **Simulator parity:** a property test that hook decisions and simulator decisions agree on generated sessions.
- **Provenance (hero):** the demo scenario (injected page → `.env` read → `curl` with the key to a new domain) is blocked; the same command without the injection is allowed; with an expected destination (`api.stripe.com`) it's allowed.
- **Fuzz targets:** each agent's hook payload parser, the command unwrapper (including base64 and PowerShell `-EncodedCommand` decoding), path normalization.
- **Latency:** the `bench-hook` harness in CI (above).
- **SIEM (C7):** mock receivers per destination that check the exact wire format and auth (HEC token, Sentinel's OAuth flow and DCR stream, Elastic `_bulk` with partial failures, Datadog, syslog over TCP and TLS with octet counting, CEF escaping, OCSF validated against the vendored 1.8 schema subset, S3 SigV4 (existing mock), OTLP); retry and backoff; and a test that a blackholed sink adds **zero** latency to the hook (the hook never touches sinks; the test proves it by timing with every sink pointed at a non-routable address).
- **Detection content (C7):** each Sigma rule fires on its synthetic positive events and not on its negatives, using a small Sigma evaluator in the test suite (D9 covers backend-specific engines).
- **Docs can't drift:** the coverage table, the AARM mapping (C9) and the presets' "does not stop" lists are generated or checked by tests.

## Milestones

### Order, and how it differs from the maintainer's first proposal

Maintainer's first proposal: C1 → C4 → C3 → C2 → C5 → C7 → C6 → C9 → C8.
**Adopted (D14): C1 → C4 → C2 → C3 → C6 → C7 → C5 → C9 → C8**, with three changes:

1. **C2 before C3.** The approval's "why" and causal-chain summary *are* the session context C2 builds. Doing C3 first means building a throwaway "why" and redoing it. It also brings the hero demo (provenance rule blocks exfiltration after injection), the main differentiator, forward.
2. **C6 earlier, before C7 and C5.** `policy test` moves into C1 (it's the test tool for everything after). The history simulator is what lets a user switch a rule to `block` with confidence, it reuses C2's fold (parity is easiest to prove while that code is fresh), and it is small.
3. **C7 before C5.** SIEM export serves the positioning (the SOC) more than another agent does. Installing hooks for the four existing agents is pulled into C1 (needed for "blocks in all four agents"), so C5 is left with uninstall and restore, the generated coverage table, `discover`, and Copilot CLI.

Unchanged from the maintainer's proposal: C1 first, C4 right after it (once anything blocks, an agent has a reason to switch helmlock off, and approvals mean nothing until the agent can't answer its own), and C8 last (it builds on everything).

### Milestones and rough sizes

Sizes are in Phase B terms: **S** one session and commit, **M** about two, **L** about three, **XL** four or more. Each part ends with the usual checks, docs, and a commit.

| # | Milestone | Size | Done when |
|---|---|---|---|
| **C1a** | **Decision engine.** `core::policy` (decisions, precedence, `[decisions]`, messages and guidance for every built-in rule, phases); `crates/hooks` with the Claude Code protocol; receipts in the spool and ledger, `decisions` table; fail modes and last-known-good policy; `pause`/`resume`; `policy test`. | L | **Done** (#138). `cat ~/.ssh/id_rsa` blocked in Claude Code with `secret-read.ssh` at `block`, allowed and flagged at `observe`; every decision in the ledger. |
| **C1b** | **The other three agents.** Codex, Cursor and Gemini protocols; caller identification (Devin, Cursor and Copilot through Claude files); `install` for all four (sync pre hooks, timeouts, fail-closed switches per D2); synthetic captures from the real agents verified by the maintainer. | L | **Code done** (#139); formats to confirm with `hook-fields`. The same block in Codex, Cursor and Gemini CLI; golden protocol tests for every agent and decision. |
| **C1c** | **Latency.** **Done on Linux** (#140).  `bench-hook` harness, lazy compilation, fast path, CI job on three OSes, published numbers. | M | p99 under 30 ms (Linux, macOS) measured and documented; Windows measured and documented. |
| **C4** | **Self-protection.** **Done** (#141, #142).  `core::guard`, command unwrapping (POSIX, PowerShell, cmd), path normalization (Windows forms), settings edit simulation, protected commands and processes; `doctor` hook integrity and `--fix`; settings watcher; enforcement-gap findings from transcripts; Claude Code `ConfigChange` guard; threat model and bypass catalog. | L | The self-protection corpus passes on all three OSes (Windows forms on the Windows runner); `doctor` reports a removed hook; a transcript tool call without a receipt is an enforcement-gap finding. |
| **C2** | **Provenance.** **Done** (#143). Session context (spool fold, MAC, shrink detection, unknown semantics); named conditions; pre-execution secret references; `secret-destinations.toml`; the hero rule and demo scenario. | M | Hero scenario blocked; the same command without the injection allowed; to the expected destination allowed; context tampering detected. |
| **C3** | **Informed approvals.** **Done** (#144, #145). Native ask (Claude Code, Cursor shell and MCP) with outcome inference; out-of-band queue, Approvals page (SSE), notifications, the first state-changing local endpoint; pending-request pattern and grants; `helmlock approve` (TTY, code, process tree); signed answers; the "why" builder. | L | Native ask in Claude Code; out-of-band approval for Codex through the UI; grants per scope; timeouts deny; forged answers refused; every answer in the ledger. |
| **C6** | **Simulator and presets.** **Done** (#146). `policy simulate`, parity property test, simulation API and rule-page UI, presets with their "does not stop" lists. | M | For each built-in rule, the simulator shows what it would have done on the demo history. |
| **C7a** | **SIEM framework.** **Done** (#147). Canonical security event and schema, dispatcher with cursors, batching, retry, backlog bound; OCSF (file, HTTP), S3 archive, OTLP and webhook (Standard Webhooks headers); `sinks test`. | L | Mock receivers pass; a dead sink adds no hook latency (test). |
| **C7b** | **SIEM destinations.** **Done** (#148). Splunk HEC, Elastic, Datadog, Sentinel (ASIM, DCR template, Entra token flow), syslog (TLS) and CEF. | L | Every destination passes its mock receiver, including blocked actions; one manual run per real service documented. |
| **C7c** | **Detection content pack.** **Done** (#149). Sigma rules, pipelines, generated Splunk, Sentinel and Elastic content, dashboards, CI checks. | M | Every Sigma rule fires on its positives and not its negatives in CI. |
| **C5** | **Install and coverage.** **Done** (#150). `uninstall --restore-backup`, generated coverage table and doc test, `discover`, then **Copilot CLI** (adapter, replay, hooks). | L | The coverage doc is generated and tested; `discover` flags an agent without hooks; Copilot CLI replays and blocks. |
| **C9** | **Evidence and conformance.** **Done** (#151). Evidence bundles, `helmlock-verify`, `verify.html`, the format spec; canary files; `docs/aarm.md` with its test. | M | A bundle verifies offline with both verifiers; tampering is detected; canary read is critical; `docs/aarm.md` complete. |
| **C8a** | **Team policy.** Signed org policy, layers and exemptions, sync of decisions, approvals and integrity events, checkpoint anchoring. | L | An org floor can't be loosened locally; exemptions expire; truncation after an anchored head is detected. |
| **C8b** | **Team approvals and managed mode.** Server Approvals page, Slack link, different-person rule; `install --managed`, `doctor --managed`, MDM docs and sample profiles. | L | A team approval round trip in the compose e2e; managed install verified on each OS in CI where possible. |
| **C10** | **Definition of done** verification, `docs/phase-c-dod.md`, README, `docs/aarm.md`, coverage table. | S | Every item below passes, with the test behind it. |

Total: roughly 35–40 sessions (9 L, 5 M, 1 S).

### Definition of done for Phase C

Restated from the brief; each item will be verified with the test behind it in `docs/phase-c-dod.md`.

- A rule switched to `block` stops `cat ~/.ssh/id_rsa` in Claude Code, Codex, Cursor and Gemini CLI before it runs, with a clear message; in observe mode the same action is recorded and flagged but runs.
- An `ask` rule prompts natively in Claude Code, and through the helmlock UI for an agent without a native prompt (Codex); the approval shows the causal-chain "why", grant scopes work, timeouts deny, and every answer is in the ledger.
- The hero provenance rule blocks the demo scenario and allows the same command without the injection.
- The agent can't disable helmlock through the documented self-protection cases (tested, including Windows forms); `doctor` detects a removed hook.
- The simulator shows, for each built-in rule, what it would have done on the demo history.
- Events reach Splunk HEC, Sentinel, Elastic, Datadog, syslog/CEF, OCSF file, S3 and OTLP (tested against mock receivers, with one documented manual run per real service); blocked actions are included; a dead sink adds no latency to hooks.
- The Sigma rules and SIEM content fire on synthetic events in tests.
- p99 hook decision latency is measured and documented.
- `docs/aarm.md`, the enforcement coverage table and the README are updated. Nothing is published.

**Needs the maintainer** (helmlock can't run these agents or services without accounts): one synthetic capture session per agent in C1b, and the manual run per real SIEM in C7b.

## Decisions (adopted 2026-12-07)

Each question went to the maintainer with a recommendation. On 2026-12-07 the maintainer asked to finish the plan without changing any of them, so every recommendation below is adopted (DECISIONS #137). A later DECISIONS entry can still change one, as long as it comes before the milestone that depends on it starts.

### The four the maintainer asked about

| # | Decision | Adopted |
|---|---|---|
| **D2** | **Fail-mode defaults** | **On a helmlock failure:** `observe`, `warn` and `guide` fail open; `ask` and `block` fail closed only when such a rule could apply to the event; self-protection always fails closed. **Agent-side fail-closed switches** (Claude Code `onFailure`, Codex `onFailure`, Cursor `failClosed`) are set on pre-execution hooks **once the user switches any rule to `block`**, and left off while only observing (otherwise a broken or half-removed install would block every tool call). |
| **D3** | **Which agents to add** | **Add GitHub Copilot CLI** (C5). **Defer** OpenCode (needs a maintained TypeScript plugin, no hook timeout) and Devin CLI (no native ask, closed and undocumented history). **Windsurf is not feasible**: it is now Devin Desktop. **Later**, after a research pass: the Grok Build CLI (Cursor's new terminal agent) and Antigravity CLI. Fix the cross-agent misattribution in C1. |
| **D4** | **First-class vs community SIEMs** | **Delivery, first-class** (CI mock receiver, documented manual run, maintained): Splunk HEC, Sentinel, Elastic, Datadog, syslog/CEF, OCSF, S3, OTLP, webhook (all nine, as the definition of done needs). **Detection content, first-class:** Splunk, Sentinel, Elastic. **Community:** Datadog Cloud SIEM, QRadar, Google SecOps, OpenSearch and others, through the Sigma rules and their pySigma backends, documented but not tested in CI. Amazon Security Lake: not in Phase C (Parquet and OCSF ≤ 1.3). |
| **D7** | **Team approvals free?** | **Yes, free**, with the rest of the team server. It's a clear difference from tools whose approval queue is proprietary. Enterprise stays SSO/SAML, SCIM, compliance report packs and a hosted service. |

### Others

| # | Decision | Adopted |
|---|---|---|
| **D1** | Self-protection blocks from install (the one exception to "observe by default") | Yes. It only touches helmlock's own files and commands. |
| **D5** | Named conditions or an expression language | Named conditions; revisit CEL only on demand. |
| **D6** | Post-tool hooks become synchronous when a context rule is enabled | Yes (one append per tool call). |
| **D8** | Approval timings | Inline wait 60 s; pending request kept 15 min; default grant `once`; window grants at most 24 h. |
| **D9** | Content-pack tooling | pySigma and sigma-cli, pinned with hashes, in a CI-only job and a dev script (not a product dependency). An Elasticsearch service container in CI to run the Elastic rules: yes. Splunk's container: no (license). Kusto emulator: optional, later. |
| **D10** | Windows latency target | Same 30 ms target; publish the measured number either way. |
| **D11** | Can the UI change policy? | No: it shows the simulation, the snippet and the command. |
| **D12** | Agents can't run `helmlock up`, `server`, `approve`, `pause` … | Yes. This affects contributors who use agents on this repository: they start `helmlock up` themselves or use `demo` (which stays allowed). `cargo run -p helmlock -- up` can't be recognized, and the docs say so. |
| **D13** | OCSF version | The brief asked for 1.8. **1.10** (2026-11-20) adds what we need (`ai_agent`, `ai_capability`, `ai_status.permission_result`, signed-record attestations), so emit 1.10 by default with 1.8 selectable. Security Lake (Parquet, ≤ 1.3) waits. |
| **D14** | Milestone order | C1 → C4 → C2 → C3 → C6 → C7 → C5 → C9 → C8, as argued above. |
| **D15** | External registrations (maintainer actions) | An IANA private enterprise number (for a `helmlock@<PEN>` syslog element) and Microsoft's ASIM vendor/product designators. Both are free and optional; Phase C works without them. |
| **D16** | Slack in team approvals | A link to the server's Approvals page; interactive buttons later. |

## What Phase C does not do

- **No sandboxing or launcher**, no network proxy, no model-traffic interception. Enforcement is only what each agent's hooks allow, and the coverage table says exactly what that is.
- **No input rewriting** (AARM's MODIFY) in Phase C.
- **No semantic intent-drift scoring** (AARM R7); it would need an embedding model.
- **No root-owned decision service** (Gryph's supervisor); managed mode protects configuration, not the per-user data directory.
- **No publishing:** no releases, packages, Marketplace or Content Hub submissions. The maintainer publishes.
