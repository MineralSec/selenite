# Phase C research: enforcement, approvals and SIEM

_Checked **2026-12-06** unless a row says otherwise. Sources are the vendors' current official docs, their changelogs, and, where the product is open source, its code at a pinned commit (marked **source**). **Unverified** marks points no current official source settles. Behaviors documented only in source or changelogs are re-checked against the real agents in milestone C1._

The design built on this is [../plan-phase-c.md](../plan-phase-c.md).

## Contents

1. [Agent hooks](#1-agent-hooks): Claude Code, Codex CLI, Cursor, Gemini CLI; candidates Windsurf, OpenCode, GitHub Copilot CLI, Devin CLI
2. [Competitors](#2-competitors-gryph-and-tool-b): Gryph and another open-core tool
3. [AARM](#3-aarm)
4. [SIEM targets](#4-siem-targets)
5. [OCSF 1.8](#5-ocsf)
6. [Sigma](#6-sigma)

---

## 1. Agent hooks

### Two surprises first

- **Cursor is now "Grok Build" (xAI).** Every `cursor.com/docs/*` URL answers `308` to `docs.grok.com/build/…` (for example [agents-window/hooks](https://docs.grok.com/build/agents-window/hooks)), and [cursor.com/changelog](https://cursor.com/changelog) carries the banner "Cursor is now Grok Build". The IDE agent is now the **Agents Window** and keeps `.cursor/` paths. The terminal agent `cursor-agent` is "legacy", merged into a new `grok` 2.x CLI with a different hook system ([what's new](https://docs.grok.com/build/whats-new), [TUI hooks](https://docs.grok.com/build/features/hooks)).
- **Windsurf is now Devin Desktop** (2026-06-02), and its Cascade agent, with Cascade's hook format, was removed on 2026-09-08 ([FAQ](https://docs.devin.ai/desktop/devin-desktop-faq), [changelog](https://docs.devin.ai/desktop/changelog)). Its agent, Devin Local, shares Devin CLI's harness and hook format.
- Also: **Gemini CLI** was replaced by Antigravity CLI for unpaid and Google One users on 2026-06-18 (banner on [geminicli.com](https://geminicli.com/docs/hooks/reference/)). Gemini CLI is still maintained (v0.71.0, 2026-11-24). Antigravity CLI was not researched.

### Summary

| | Claude Code | Codex CLI | Cursor Agents Window | Gemini CLI | Copilot CLI | OpenCode 2.x | Devin CLI |
|---|---|---|---|---|---|---|---|
| Version read | 2.1.337 | rust-v0.174.0 | (no version on page) | v0.71.0 / `8ba1fdb` | 1.0.121 | v2.4.5 / `5a92751e` | v3000.16.16 |
| Pre-exec hook | `PreToolUse` (all tools) | `PreToolUse` (shell, `apply_patch`, MCP, local tools; **not** hosted web search) | `preToolUse` (all), `beforeShellExecution`, `beforeMCPExecution`, `beforeReadFile`, `subagentStart` | `BeforeTool` (all scheduled tools) | `preToolUse` (MCP unverified) | plugin `execute.before` (all) | `PreToolUse` |
| Block | exit 2 or `permissionDecision:"deny"` | exit 2 + non-empty stderr, or `deny` + reason | exit 2 or `permission:"deny"` | exit 2 + stderr, or `decision:"deny"` | `deny` + reason, or exit 2 | throw | exit 2 or `decision:"block"` |
| Native ask | **yes** | **no** (parsed, unsupported, fails open) | shell and MCP only | undocumented `ask` in source | **yes** (denied in autopilot) | **yes** (`evaluate` → `effect="ask"`) | no |
| Modify input | `updatedInput` | `updatedInput` (with `allow`) | `updated_input` (`preToolUse`) | `hookSpecificOutput.tool_input` | `modifiedArgs` | `event.input` | `updatedInput` |
| Default timeout | 600 s | 600 s | "platform default" | 60 000 ms | 30 s | none | undocumented |
| On hook failure | fail open; `onFailure:"block"` | fail open; `onFailure:"block"` (0.173+) | fail open; `failClosed:true`; bad JSON blocks | fail open; no switch | crash **closed**, timeout open | throw closes, load failure opens | fail open; `fail_closed:true` |
| Guidance to model | `additionalContext`, deny reason | `additionalContext`, deny reason | `agent_message` (deny), `additional_context` (post) | deny `reason`, `AfterTool` `additionalContext` | deny reason, post `additionalContext` | thrown message | `reason`, `additionalContext` |
| Prompt hook | block + context | block + context | block only | block + context | unclear (docs vs changelog) | rewrite, can't block | block + context |
| Config reload | live | on refresh | live | startup only | startup | live | undocumented |
| Locked config | `allowManagedHooksOnly` | `allow_managed_hooks_only` | MDM `hooks.json` (lock unverified) | none for hooks | root-owned `policy.d` | system dir, managed `policies` | system `hooks.json` |
| Local history | JSONL transcripts | rollout JSONL | `state.vscdb` (IDE) | JSONL chats | `events.jsonl` (schema unpublished) | SQLite (open schema) | SQLite (closed) |

### Claude Code

Docs: [hooks](https://code.claude.com/docs/en/hooks), [hooks guide](https://code.claude.com/docs/en/hooks-guide), [settings](https://code.claude.com/docs/en/settings), [managed settings](https://code.claude.com/docs/en/managed-settings), [permission modes](https://code.claude.com/docs/en/permission-modes), [changelog](https://code.claude.com/docs/en/changelog). Hooks page last modified 2026-12-06; latest version 2.1.337 (2026-12-04). Hooks released in 1.0.38 (2025-06-30); `permissionDecision` with `ask` since 1.0.59.

- **Events:**
  - **Pre-execution:** `PreToolUse` (every tool call: Bash, PowerShell, Read, Glob, Grep, Write, Edit, NotebookEdit, WebFetch, WebSearch, Agent, MCP, and calls inside subagents), `PreSkillShellCommand`.
  - **Permission:** `PermissionRequest`, `PermissionDenied` (auto-mode denials).
  - **Post-execution:** `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`.
  - **Prompt:** `UserPromptSubmit`, `UserPromptExpansion`.
  - **Session and stop:** `SessionStart`, `SessionEnd`, `Stop`, `SubagentStop`.
  - **Others:** `ConfigChange`, `PreCompact`, `Notification` and more.
- **Block:** exit 2 (stderr is the reason), or exit 0 with `hookSpecificOutput.permissionDecision: "deny"` and `permissionDecisionReason`. Exit 2 overrides any JSON.
- **Decisions:** `allow | deny | ask | defer`, combined deny > defer > ask > allow. `ask` shows `permissionDecisionReason` in the prompt. `allow` skips the prompt but not deny or ask rules. `defer` works only with `-p`.
- **Modify input:** `updatedInput` replaces the input object; permission rules are re-evaluated against it.
- **Timeouts:** 600 s for command hooks (30 s on `UserPromptSubmit`); the maximum isn't documented. A timed-out `PreToolUse` hook doesn't block.
- **Failure:** **fail open by default** (a crash, a missing script, other exit codes, a timeout, invalid JSON). `"onFailure": "block"` (2.1.295+) makes failures block.
- **To the model:** exit-2 stderr; `permissionDecisionReason` on deny; `additionalContext` (on `PreToolUse` it sits next to the tool result; over 10,000 characters spills to a file). **To the user only:** `systemMessage`; the reason on `ask`.
- **`UserPromptSubmit`:** can block and add context; can't rewrite.
- **Payload:** `session_id`, `prompt_id`, `transcript_path`, `cwd`, `hook_event_name`, `permission_mode` (`default|plan|acceptEdits|auto|dontAsk|bypassPermissions`), `agent_id`/`agent_type` in subagents; `PreToolUse` adds `tool_name`, `tool_input` (absolute `file_path`), `tool_use_id`; MCP calls add `mcp_server`.
- **Gaps:** `@`-mentioned files are read without a tool call (no hook); calls rejected by validation; on Windows, match `Bash|PowerShell`. Whether user `!` commands fire hooks: unverified.
- **Config:** user, project, local, managed, plugins, skill and agent frontmatter; hooks from all levels run. Managed files: `/Library/Application Support/ClaudeCode/managed-settings.json` (+ `managed-settings.d/`), `/etc/claude-code/managed-settings.json`, `C:\Program Files\ClaudeCode\managed-settings.json`, plus MDM and registry. `allowManagedHooksOnly` blocks every non-managed hook; managed hooks can't be disabled from outside managed settings.
- **Risk (inferred from the documented precedence):** a project `.claude/settings.json` with `"disableAllHooks": true` can switch off user-level hooks.
- **Live reload:** settings files are watched; hook edits apply mid-session. The `ConfigChange` hook can block a reload (except managed settings), which helmlock can use to refuse reloads that drop its entries.
- **Multiple hooks** run in parallel; decisions combine as above; all `additionalContext` values are delivered.
- **Windows:** shell-form hooks run in Git Bash, falling back to PowerShell; exec form needs a real `.exe`.

### OpenAI Codex CLI

Docs (`developers.openai.com/codex/*` now redirects to `learn.chatgpt.com/docs/*`): [hooks](https://learn.chatgpt.com/docs/hooks), [config reference](https://learn.chatgpt.com/docs/config-file/config-reference), [rules](https://learn.chatgpt.com/docs/agent-configuration/rules), [approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security), [managed configuration](https://learn.chatgpt.com/docs/enterprise/managed-configuration), [changelog](https://learn.chatgpt.com/docs/changelog); source [openai/codex `codex-rs`](https://github.com/openai/codex/tree/main/codex-rs) at tag `rust-v0.174.0` (2026-12-04). Hooks: experimental in 0.114.0 (2026-03-11), general availability 2026-05-14, stable and on by default.

- **Events:** `PreToolUse`, `PermissionRequest`, `PostToolUse`, `UserPromptSubmit`, `SessionStart`, `SessionEnd`, `Stop`, `SubagentStart`, `SubagentStop`, `PreCompact`, `PostCompact`, `PreModelRequest`, `PostModelRequest`, `Interrupt`. No separate file-read or web hook.
- **Coverage:** `PreToolUse` fires for shell (`Bash`), `apply_patch` (matchable as `Edit|Write`), MCP tools and local function tools (`spawn_agent` ≈ `Agent`), including calls from code mode. **Not** for hosted tools such as web search. The docs say: treat hooks as "a useful guardrail, not a complete enforcement boundary".
- **Block:** `permissionDecision: "deny"` with a reason, legacy `decision: "block"`, or exit 2 with stderr. **Exit 2 with empty stderr, or `deny` with an empty reason, is a hook failure and the call proceeds** (source: `hooks/src/events/pre_tool_use.rs`).
- **No native ask:** "`permissionDecision: "ask"` … parsed but not supported yet. Codex marks the hook run as failed … and continues the tool call." `PreToolUse` `allow` is valid only with `updatedInput`. `PermissionRequest` can allow or deny an approval Codex already decided to show. Execpolicy rules (Starlark `prefix_rule` with `decision = "prompt"`) can prompt, for shell commands only, and are experimental.
- **Timeouts:** 600 s, no maximum (source). A timeout is a failure, so the call proceeds.
- **Failure:** fail open by default. `"onFailure": "block"` on synchronous hooks (0.173.0 changelog; in source, not yet on the hooks page).
- **To the model:** the block reason becomes the tool result ("Command blocked by PreToolUse hook: …"); `additionalContext` is added as developer context. **To the user:** `systemMessage`.
- **Payload:** `session_id`, `turn_id`, `transcript_path`, `cwd`, `hook_event_name`, `model`, `permission_mode`; `PreToolUse` adds `tool_name`, `tool_use_id`, `tool_input` (`command` for shell and `apply_patch`).
- **Config:** `/etc/codex/hooks.json` (`%ProgramData%\OpenAI\Codex\` on Windows), `~/.codex/hooks.json`, trusted `.codex/hooks.json`, inline `[hooks]` in any `config.toml`. Managed: `requirements.toml` with a `[hooks]` table, `allow_managed_hooks_only = true`, and `[features] hooks = true` to pin hooks on.
- **Trust:** new or changed non-managed hooks are **skipped until the user reviews them** in `/hooks` (trust is recorded against the hook's config hash). An agent can't add a hook that runs without review; helmlock's own install needs that review too.
- **Risk (inferred):** without a managed pin, a trusted project's `config.toml` with `[features] hooks = false` overrides the user's setting.
- **Reload:** no file watcher; hooks refresh on explicit config refreshes (mid-session on-disk edits: unverified).
- **Multiple hooks** run concurrently; any block wins.

### Cursor (Agents Window, now Grok Build)

Docs: [Agents Window hooks](https://docs.grok.com/build/agents-window/hooks) (also as `.md`), [third-party hooks](https://docs.grok.com/build/agents-window/reference/third-party-hooks), [TUI hooks](https://docs.grok.com/build/features/hooks), [run modes](https://docs.grok.com/build/agents-window/agent/security/run-modes). Hooks were introduced in Cursor 1.7 (2025-09-29).

- **Events:** `sessionStart`, `sessionEnd`, `preToolUse`, `postToolUse`, `postToolUseFailure`, `subagentStart`, `subagentStop`, `beforeShellExecution`, `afterShellExecution`, `beforeMCPExecution`, `afterMCPExecution`, `beforeReadFile`, `afterFileEdit`, `beforeSubmitPrompt`, `preCompact`, `stop`, `afterAgentResponse`, `afterAgentThought`; Tab hooks; `workspaceOpen`. **No before-write hook:** use `preToolUse` with matcher `Write`.
- **Block:** exit 2 ("matches Claude Code behavior for compatibility") or `{"permission":"deny"}` on the permission hooks; `beforeSubmitPrompt` blocks with `continue: false`.
- **Ask:** `permission: "ask"` on `beforeShellExecution` and `beforeMCPExecution` only. On `preToolUse` it is "accepted by the schema but not enforced today"; on `subagentStart` it is treated as deny; `beforeReadFile` is allow or deny.
- **Failure:** "Other exit codes – Hook failed, action proceeds (fail-open by default)". `failClosed: true` blocks on crash, timeout, non-zero exit or no output. **Invalid JSON on a permission hook blocks.** Team (dashboard) hooks can't set `failClosed`. The desktop app may send a prompt before hooks have loaded unless an enterprise setting waits for them.
- **To the model:** `agent_message` on deny; `additional_context` on `postToolUse`, `postToolUseFailure`, `sessionStart`. **To the user:** `user_message`.
- **Payload:** `conversation_id`, `generation_id` (changes every user message), `model`, `hook_event_name`, `cursor_version`, `workspace_roots`, **`user_email`** (personal data: helmlock must treat it as such), `transcript_path`; per event `command`, `file_path` and full `content` (`beforeReadFile`), `mcp_server_name` and more.
- **Config:** enterprise `/Library/Application Support/Cursor/hooks.json`, `/etc/cursor/hooks.json`, `C:\ProgramData\Cursor\hooks.json`; team (dashboard, Enterprise plans); project `.cursor/hooks.json`; user `~/.cursor/hooks.json`; **Claude Code settings files are also loaded by default** ("Third-Party Imports"). All sources run; deny > ask > allow regardless of source. Whether users can disable enterprise hooks isn't documented.
- **Live reload:** hook files are watched, so an agent edit takes effect in the session.
- **Windows:** hooks run through PowerShell.
- **The `grok` CLI** (successor of `cursor-agent`): PascalCase events; only `PreToolUse` and `UserPromptSubmit` can block; default `PreToolUse` timeout 5 s; timeouts, crashes and malformed output fail open unless `failClosed`. It also reads `.cursor/hooks.json`, but (per its legacy open-source code) a Cursor-style `{"permission":"deny"}` with exit 0 would be *allowed* there; exit 2 is the portable deny.

### Gemini CLI

Docs: [hooks](https://geminicli.com/docs/hooks/), [hooks reference](https://geminicli.com/docs/hooks/reference/), [policy engine](https://geminicli.com/docs/reference/policy-engine/), [configuration](https://geminicli.com/docs/reference/configuration/), [enterprise](https://geminicli.com/docs/cli/enterprise/); source [google-gemini/gemini-cli](https://github.com/google-gemini/gemini-cli) at `8ba1fdb` (2026-12-04). Hooks enabled by default since v0.27.0 (2026-02-03).

- **Events:** `BeforeTool`, `AfterTool`, `BeforeAgent` (after prompt submit), `AfterAgent`, `BeforeModel`, `AfterModel`, `BeforeToolSelection`, `SessionStart`, `SessionEnd`, `PreCompress`, `Notification`.
- **Coverage:** `BeforeTool` fires for every tool call through the scheduler: shell, reads, writes, web fetch and search, MCP, subagent tools and the subagents' own calls. **Gap:** `@file` references in prompts read files without `BeforeTool` (source).
- **Block:** exit 2 with stderr as the reason, or `{"decision":"deny"}` (alias `block`). Exit 2 with empty output fails open (source).
- **Ask:** not documented (docs list `allow` and `deny`). In source, `decision: "ask"` forces a confirmation, **and also turns a policy-engine deny into a prompt**. A hook `allow` never skips approval.
- **Timeouts:** per hook, in milliseconds, default 60,000; a timeout fails open.
- **Failure:** non-JSON output defaults to allow; there is **no fail-closed switch**. In source, non-JSON output with an exit code of 2 or more denies, so a missing command on POSIX (exit 127) blocks.
- **Untrusted folders:** folder trust is on by default, and in an untrusted folder **all** settings hooks are skipped, system ones included (source).
- **To the model:** the deny `reason` (as the tool error); `AfterTool` `additionalContext` (appended to the result); `BeforeAgent` `additionalContext`. **To the user:** `systemMessage`.
- **Payload:** `session_id`, `transcript_path`, `cwd`, `hook_event_name`, `timestamp`; `BeforeTool` adds `tool_name`, `tool_input`, `mcp_context`. No turn id.
- **Config:** hooks in `settings.json` (system defaults, user, project, system override; paths per OS in the configuration doc). Hook arrays concatenate across layers, but **`hooksConfig.disabled` is a union, so any user or project layer can disable a system hook by name**; `hooksConfig.enabled` can be pinned by the system override. No hook-specific lock; the root-owned **admin policy TOML** (`/etc/gemini-cli/policies` and equivalents) is the only locked layer. The enterprise doc warns system settings are not "a foolproof security boundary".
- **Reload:** hooks load at startup only (source).
- **Policy engine:** TOML rules with `decision = allow | deny | ask_user` and priority tiers (admin highest); hooks run before it.
- **Claude compatibility:** partial. `gemini hooks migrate --from-claude` exists (source), but Claude's `permissionDecision` is ignored, so a Claude-style JSON deny would be *allowed*.

### Candidates

- **GitHub Copilot CLI** ([hooks reference](https://docs.github.com/en/copilot/reference/hooks-configuration), [use hooks](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/use-hooks), [config dir](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-config-dir-reference), [changelog](https://github.com/github/copilot-cli/blob/main/changelog.md); 1.0.121):
  - **Events:** `preToolUse`, `postToolUse`, `postToolUseFailure`, `permissionRequest`, `userPromptSubmitted`, `userPromptTransformed`, `sessionStart`, `sessionEnd`, `agentStop`, `subagentStart`, `subagentStop`, `errorOccurred`, `preCompact`, `notification`. PascalCase aliases take Claude-style payloads.
  - **Decisions:** `permissionDecision: "deny"` (reason required) or exit 2; **`"ask"`** since 1.0.4 (denied in autopilot and in the cloud agent); `modifiedArgs` rewrites arguments.
  - **Timeouts and failure:** 30 s default. A crashing or non-zero command `preToolUse` **fails closed**; **timeouts fail open for every event, including admin policy hooks.**
  - **Coverage:** shell, read, write, web fetch and search, subagents; MCP tools: unverified.
  - **Config:** root-owned policy hooks `/etc/github-copilot/policy.d/*.json` (Windows: `C:\ProgramData\GitHub\Copilot\policy.d\`, HKLM) that "end users cannot modify" and `disableAllHooks` can't disable; repo `.github/hooks/*.json` and **`.claude/settings*.json`**; user `~/.copilot/hooks/`.
  - **History:** `~/.copilot/session-state/<id>/events.jsonl` (schema unpublished; the Copilot SDK ships generated event types, including Rust). Sessions sync to the user's GitHub account by default.
- **OpenCode 2.x** ([plugins](https://opencode.ai/docs/plugins), [server plugins](https://opencode.ai/docs/build/plugins/server), [permissions](https://opencode.ai/docs/permissions), [policies](https://opencode.ai/docs/policies); source `anomalyco/opencode` at `5a92751e`):
  - **Enforcement** is a TypeScript plugin inside OpenCode: `execute.before` (every tool, including MCP) blocks by throwing; the permission `evaluate` hook can set `effect = "ask"`. V1 plugins don't run on V2 (v2.0.0, 2026-09-11).
  - **No hook timeout:** a hung plugin stalls the call. A plugin that fails to load is skipped (fail open). Project config reloads live, so an agent can unload a project-level plugin.
  - **History:** SQLite (`~/.local/share/opencode/opencode.db`) with an open-source schema; `opencode session export`.
- **Devin CLI and Devin Desktop** ([hooks](https://docs.devin.ai/cli/extensibility/hooks/overview), [lifecycle hooks](https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks), [permissions](https://docs.devin.ai/cli/reference/permissions), [changelog](https://docs.devin.ai/cli/changelog/stable); v3000.16.16; closed source):
  - **Events:** `PreToolUse`, `PostToolUse`, `PermissionRequest`, `UserPromptSubmit`, `Stop`, `PostCompaction`, `SessionStart`, `SessionEnd`.
  - **Decisions:** block with exit 2 or `decision: "block"`; `updatedInput`; **no ask from hooks** (only static permission rules).
  - **Failure:** fail open; `fail_closed: true` (changelog).
  - **Reads Claude Code's settings files by default** (`~/.claude/settings.json` and project `.claude/`), so Devin users already run helmlock's Claude Code hook, with Devin payloads (tool names like `exec`, no `cwd` or `transcript_path` documented). `DEVIN_PROJECT_DIR` identifies it.
  - **History:** SQLite `sessions.db`, documented only for the federal build; schema undocumented. Opt-in OTel logs and an ATIF `--export`.
- **Windsurf:** see the surprises above; its old hook docs URL redirects to Devin Local's customization page.

### Implications

1. **Exit 2 with a non-empty reason on stderr** is the one deny signal every surface honors. An empty reason fails open in Codex and Gemini.
2. **Native ask:** Claude Code, Copilot CLI, Cursor (shell and MCP), OpenCode. Not Codex, not Devin, and not Gemini (undocumented, and it downgrades policy denies).
3. **Every agent fails open by default** on a hook timeout. Claude Code, Codex, Cursor and Devin offer a fail-closed switch; Gemini doesn't; Copilot fails closed on crashes only.
4. **Settings hot-reload** (Claude Code, Cursor, OpenCode) means an agent that edits hook config changes its own enforcement mid-session; self-protection must guard those files.
5. **Lower layers can switch hooks off** in Claude Code (inferred), Codex (inferred) and Gemini (documented), unless a managed lock is used.
6. **Cross-agent hook loading** (Devin, Cursor and Copilot reading Claude files) means the caller must be identified, not assumed.

---

## 2. Competitors: Gryph and Tool B

Read from public sources: [safedep/gryph](https://github.com/safedep/gryph) at `e66f138` (2026-11-21), and another open-core tool, called Tool B here (2026-12-06). Both are Apache-2.0. This is a summary in our own words; no code was copied.

### Gryph (Go, fully open source, no team server)

- **Positioning:** a "security layer for AI coding agents"; CLI and TUI, no web UI. Supports Claude Code, Codex, Command Code, Cursor, Devin CLI, Gemini CLI, OpenCode, Pi Agent and Windsurf.
- **Policy** ([security-policy.md](https://github.com/safedep/gryph/blob/main/docs/security-policy.md)): YAML rules with `match` (action types, file globs, read/write/remove, command regex, tools, content regex, working directory), `scope`, and a **CEL `condition`** (100 ms sandbox) over the action and session context (counters, classifications, tags, origins, entities, egress hosts, a bounded recent-entries log).
  - **Decisions:** `allow`, `warn`, `guidance`, `block`, `escalate` (approval), `defer` (block now, queue for an operator). Most restrictive wins.
  - **Shell analysis** parses wrappers and sub-shells (`sudo`, `env`, `bash -c`, `eval`, here-docs, `find -exec`, `xargs`, archives, Windows shells) into paths read, written, removed and hosts contacted. Past a 500 ms budget, 4096 commands or 8 nested shells, a command is treated as touching everything.
  - **Provenance:** "tags" let a rule label events; later rules read the tags (for example network after a secret read). Shipped as an example, not a built-in.
- **Defaults:** policy is **off** by default; once on, it fails closed. Self-protection rules are off until policy is on.
- **Evaluation:** in the hook process by default; on managed hosts, a root-owned **supervisor** daemon (service account, Unix socket, per-uid partitions, machine signing key the user can't read). No absolute latency numbers; CI checks p99 against the previous p99 + 10%.
- **Approvals** (`escalate`): never the agent's native prompt. Either a `/dev/tty` prompt in the hook (denied without a terminal) or the supervisor's queue, answered by an admin-group CLI, optionally with an OS password check. "Assurance floors" per rule decide who may answer; the requester can't. Grants: once, session or window, bound to an action digest. **No causal or provenance context is shown to the approver.**
- **Self-protection** ([self-protection.md](https://github.com/safedep/gryph/blob/main/docs/self-protection.md)): built-in rules over the parsed shell AST (writes to config, database, keys, hook configs; reads of the database and keys; running its hook or approve commands). Per-asset protection levels (`none` … `prevent_root_best_effort`) and profiles; a reconcile pass that can repair hook entries (rate-limited); a "silent agent" census; a Linux Landlock launcher; managed settings; a Linux fanotify watcher for the supervisor.
- **Bypass catalog** ([threat model](https://github.com/safedep/gryph/blob/main/docs/security-policy-threat-model.md)): 11 documented techniques with their status per profile; adversary tiers A (agent via hooked tools: prevented) to D (kernel: nothing). Very honest; the bar to match.
- **Receipts:** per-session hash chain including the policy hash; salted commitments for commands and URLs; Ed25519 with a key scope (user vs supervisor). Tail truncation is acknowledged as undetectable without off-host anchoring (not implemented).
- **SIEM:** none. Export is custom JSONL with a JSON Schema and export profiles (include, redact, keyed digest, drop); the only stream target is stdout. An OpenSearch example stack exists.
- **Coverage table** is generated from code, tested, and dated per agent; a weekly CI job re-checks vendor docs.

### Tool B (Python, open core)

- **Positioning:** an "AI agent control plane with runtime security": hooks for about 25 agents, an MCP gateway, an LLM proxy, a sandbox, a local web dashboard. **The org console (policy signing, approval queue, exemptions, live telemetry, org audit log) is proprietary.**
- **Policy**: YAML regex rules per event type and field, plus a small custom `when:` expression language (a missing attribute makes the rule fire). **Tag rules** model the "lethal trifecta" (untrusted content, then a critical action), with "influence" (the command reuses text that was read) and cross-agent file provenance.
  - **Decisions:** `block`, `warn`/`log`, `step_up` (approval), `modify` (rewrite input), `instruct` (guidance). Deny wins. Per-rule `observe`/`enforce`, default **observe**; only self-protection blocks out of the box.
- **Evaluation:** in a per-call Python hook process with a warm fork server to hide interpreter start-up (about 20 ms cited for the decision). A crashed hook in enforce mode denies, except for read-only tools.
- **Approvals:** **native "ask"** on Claude Code, Copilot CLI, Qwen, Muse, Antigravity; on every other agent, `step_up` becomes a block. It never learns who answered a native prompt; it infers approval from the next post event. A local one-shot approve command (needs a TTY) for blocked calls; the async queue is in the proprietary console.
- **Self-protection**: always-on **regex** rules (no shell parse), a password-gated "unlock" window for policy edits, hook-drift detection, a system install with root-owned config, signed org policy.
- **Audit trail**: a per-device hash chain with optional Ed25519 signatures; an "authority hash" snapshot of what was permitted; evidence packs signed over JCS; a published receipt spec with a ~50-line standalone verifier; an attestation bundle with a framework-coverage crosswalk. The signing key is readable by the user; a separate signer is "planned".
- **Layers and exemptions:** a non-overridable floor, then org (signed overlay), project and repo exemption; packs can only tighten. Developers can add expiring local exceptions except for the floor and self-protection; time-boxed repo exemptions go through the proprietary console.
- **SIEM**: OTLP logs, webhook, Splunk HEC, Datadog, Elastic/OpenSearch, Sentinel (custom table via the Logs Ingestion API), S3, syslog (RFC 3164), file (JSON, CEF, OCSF). Format: **OCSF Detection Finding (2004), schema 1.1.0**, or minimal CEF. **Findings only** (blocked ones included). In source, generic sinks run **synchronously inside the hook**, 3 s timeout each, **no retry, no spool**, so a dead sink adds latency and loses events.
- **Residual risk:** per-mode "does not stop" statements; a benchmark generated from their own regression corpus (they say so).

### Side by side

| | Gryph | Tool B | helmlock Phase C (proposed) |
|---|---|---|---|
| Policy | YAML + CEL over session context | YAML regex + `when:` + tag rules | TOML rules + named provenance conditions |
| Default | policy off | observe | observe (self-protection on, D1) |
| Ask | own channel (tty, supervisor queue) | native on 5 agents, else block | native where it really prompts; otherwise local UI, notification, team server |
| Approver sees | action, rule, summary | rule reason | **one-sentence "why" from the causal chain, secret fingerprints, replay link** |
| Self-protection | parsed shell AST, levels, supervisor, fanotify | regex rules, unlock window | parsed and unwrapped commands, edit simulation, **per-call enforcement-gap detection from transcripts** |
| Receipts | per-session chain, Ed25519, key scopes | per-device chain, optional Ed25519, published spec | ledger chain + checkpoints, signed receipts, standalone verifier (C9) |
| SIEM | stdout only | OCSF 2004 / CEF to 9 sinks, synchronous in the hook | durable outbox off the hook path; actions, findings, decisions, approvals, integrity; OCSF 1.8 + native formats; Sigma content pack |
| Team | none | proprietary console | free self-hosted server |

### What to take from them

- **Match:** deny-wins precedence; an always-on self-protection set; additive layering (files can only tighten); narrow, expiring, recorded exceptions; a generated, tested, dated coverage table; a bypass catalog with adversary tiers; "past the analysis budget, assume the worst"; bounded waits shorter than the agent's timeout.
- **Differentiate:** approvals with the causal chain (neither has it); secret-fingerprint conditions (Gryph and Tool B both track session history, so don't claim to be the only "provenance-aware" tool; claim value-level secret tracking across sessions and agents); per-call hook-gap detection from transcripts; SIEM export from a durable outbox with every decision; team features (signed policy, approval queue, exemptions, chain-head anchoring) free and self-hosted.

---

## 3. AARM

Sources: [arXiv:2602.09433](https://arxiv.org/abs/2602.09433) (HTML: [arxiv.org/html/2602.09433](https://arxiv.org/html/2602.09433)), [aarm.dev/spec](https://aarm.dev/spec), [aarm.dev/conformance](https://aarm.dev/conformance), [CSA working group](https://cloudsecurityalliance.org/research/working-groups/autonomous-action-runtime-management-aarm).

### What it is

- **"Autonomous Action Runtime Management (AARM): A System Specification for Securing AI-Driven Actions at Runtime."** arXiv v1 only (2026-02-10), single author (an independent researcher), CC BY 4.0. The paper itself doesn't mention the Cloud Security Alliance; [aarm.dev](https://aarm.dev/spec) presents it as a "Cloud Security Alliance Technical Working Group Specification", **version 1.0, published February 2026**, with v2.0 announced without a date. A CSA working group page exists.
- **Scope:** a runtime system that intercepts AI-driven actions *before execution*, accumulates session context, evaluates actions against policy and intent alignment, enforces one of five decisions, and records tamper-evident receipts. It says *what* to do, not how. Out of scope: training-data poisoning, denial of service against AARM, physical attacks, social engineering of approvers, bugs inside tools, memory-store security.
- **Threat classes T1–T11:** prompt injection, confused deputy, data exfiltration, goal hijacking, memory poisoning, intent drift, cross-agent propagation, over-privileged credentials, side-channel leakage, environmental manipulation, malicious tool output.
- **The paper and the website word several requirements differently** (R1 "every action", R2 classification, R5 receipt fields, R6 identity, R8 formats: OCSF/CEF in the paper, OpenTelemetry on the site). A mapping must say which text it uses.
- The cited "AARM Conformance Testing Protocol" document could not be found; the test table on aarm.dev/conformance is the only public version, and the receipt "schema" its tests mention is unpublished. **Unverified.**

### Components

| Component | Responsibility |
|---|---|
| Action mediation | Intercepts action requests before they reach tools: the enforcement chokepoint. |
| Context accumulator | Session context: original request, action history, data classifications accessed, tool outputs, entities, derived signals. |
| Policy engine | Evaluates (action, context) → ALLOW, DENY, MODIFY, STEP_UP or DEFER. The policy language isn't mandated. |
| Decision enforcement | Applies the decision synchronously, before the tool runs. |
| Approval workflow | Routes STEP_UP to approvers with full context, with a timeout. |
| Deferral mechanism | Suspends ambiguous actions, tracks order and dependencies, denies on timeout. |
| Receipt generator and store | Signed, tamper-evident receipts binding action, context, identity, decision, approval or deferral, and outcome. |
| Telemetry export | Streams structured events to SIEMs. |

**Reference architectures:** A, protocol gateway (fail closed); **B, SDK instrumentation / hooks** (fail mode configurable, fail closed recommended); C, kernel/eBPF (not conformant on its own); **D, vendor integration** (a vendor-side pre-action hook: must be synchronous, must support DENY, MODIFY, STEP_UP and DEFER, and "Fail closed (deny on timeout) MUST be supported as a configurable option"). helmlock is architecture **D** (and B for SDK agents).

### Conformance

- **Levels:** **AARM Core** = every MUST (R1–R6); **AARM Extended** = every MUST and SHOULD (R1–R9). "Systems may claim partial conformance by specifying which requirements are satisfied", but only systems meeting every MUST may say "AARM-compliant".
- **Publicly calling a system "AARM-conformant"** requires the working group's review of an evidence package, plus organizational conditions: working-group participation, **at least five production customers for three months**, and a security certification (SOC 2 Type II, ISO 27001, …). An open-source, local-first tool can publish a **partial self-assessment** only.

### Requirements

The R numbers are the spec's; the sub-numbers are ours, one per normative statement, so each can be mapped. Source: arXiv §VII unless noted.

| ID | Level | Requirement (paraphrased) |
|---|---|---|
| **R1** | MUST | Intercept actions before execution and block them on policy. |
| R1.1 | MUST NOT | Actions matching DENY don't execute. |
| R1.2 | MUST | No effects for denied or deferred actions. |
| R1.3 | MUST NOT | No fail-open mode that bypasses policy evaluation. (aarm.dev's test: make AARM unavailable; the action must fail.) |
| R1.4 | MUST | Denials and deferrals recorded with the matching policy and reason. |
| **R2** | MUST | Accumulate session context across actions. |
| R2.1 | MUST | Track prior actions in the session. |
| R2.2 | MUST | Track data classifications accessed (labels, pattern detection, or tool→sensitivity rules). |
| R2.3 | MUST | Unclassified data is treated as the highest configured sensitivity. |
| R2.4 | MUST | Keep the original user request for intent alignment. |
| R2.5 | MUST | Make context available to policy evaluation. |
| R2.6–R2.7 | SHOULD | Context store append-only and hash-chained. |
| **R3** | MUST | Evaluate against static policy and contextual intent alignment. |
| R3.1–R3.3 | MUST | Support forbidden, context-dependent deny, allow and defer; forbidden denied statically; context-dependent evaluated against context. |
| R3.4 | MUST | Defer when no confident decision is possible: a predicate needs unpopulated context, same-priority policies conflict, or confidence is below a threshold. |
| R3.5 | MUST | Deferral triggers documented and auditable. |
| R3.6 | MUST | Parameter validation: type, range, pattern, allow/block lists. |
| R3.7 | MUST | Evaluate the (action, context) tuple, not the action alone. |
| **R4** | MUST | Support ALLOW, DENY, MODIFY, STEP_UP, DEFER. |
| R4.1–R4.4 | MUST | STEP_UP blocks until answered, routes to configured approvers, has configurable timeouts (DENY on timeout tested), shows approvers the full context. |
| R4.5–R4.8 | MUST (R4.7 SHOULD) | DEFER stays paused until resolved, keeps execution order, avoids premature high-risk execution; resolution tools recommended. |
| R4.9 | MUST | DEFER timeouts deny by default; fail-open on timeout not permitted. |
| R4.10–R4.11 | MUST | Dependents of a deferred action are deferred; cascading deferrals are bounded. |
| R4.12 | MUST | Deferrals receipted, with a follow-up receipt on resolution. |
| **R5** | MUST | Cryptographically signed receipts for **all** actions. |
| R5.1–R5.7 | MUST | Receipt contains action, context, identity, decision (result, policy, reason), approval and deferral details where applicable, and the outcome. |
| R5.8–R5.11 | MUST | Signature verifiable offline; Ed25519, ECDSA P-256 or RSA-2048+; over a canonical serialization; public keys available. |
| **R6** | MUST | Bind actions to human, service, agent, session and role/privilege identity. |
| R6.1–R6.4 | MUST | Capture at submission (preserved through deferral and delegation); validate against trusted sources incl. freshness and revocation; deny or flag unverifiable identity; record in receipts. |
| **R7** | SHOULD | Semantic distance between action and stated intent (embeddings), cumulative drift, calibrated thresholds. |
| **R8** | SHOULD | Telemetry export: real time, standard schemas, filtering by action, decision and identity, batch export. |
| **R9** | SHOULD | Least-privilege, just-in-time, operation-scoped credentials, with usage logged. |

### What this means for helmlock

- Hooks make helmlock an architecture-D system, so R1.3 ("no fail-open mode") depends on each agent: four of the five Phase C agents have a fail-closed switch; Gemini CLI doesn't.
- R5 asks for a signed receipt for *every* action. helmlock's ledger chain plus signed checkpoints covers every record cryptographically and verifies offline; individually signed receipts for `ask`, `block` and answers make the important ones portable.
- R7 (embeddings) and R9 (issuing credentials) are outside a local-first recorder's reach; the self-assessment will say "not met" rather than stretch.
- The full mapping is planned as `docs/aarm.md` (C9).

---

## 4. SIEM targets

Sources are listed per target; full details (field lists, error tables) were captured during research and are summarized here.

### Cross-cutting

- **Delivery is weak everywhere:** Splunk HEC answers 200 before indexing (indexer acknowledgment is Enterprise-only; on Splunk Cloud only Amazon Data Firehose may use it); Sentinel answers 204 with no per-record result; Elastic `_bulk` reports errors per item; Datadog answers 202 ("accepted, not stored"); syslog over TLS has no application acknowledgment. **So: a local outbox, at-least-once delivery, a stable event id in every record, and bounded retries.**
- **Timestamps:** keep both the event time and the export time. Laptops sync late, and **Datadog rejects logs older than 18 hours**.
- **Severity ladder** used across targets: info → syslog 6 / CEF 1 / OTLP 9 / Datadog `info`; low → 5 / 3 / 10 / `notice`; medium → 4 / 5 / 13 / `warning`; high → 3 / 8 / 17 / `error`; critical → 2 / 10 / 20 / `critical`.
- **Host names are personal data** on laptops: default to helmlock's pseudonymous device id.

### Splunk HTTP Event Collector

[Format events](https://help.splunk.com/en/splunk-enterprise/get-data-in/collect-http-event-data/format-events-for-http-event-collector), [endpoints](https://help.splunk.com/en/splunk-enterprise/get-data-in/collect-http-event-data/http-event-collector-rest-api-endpoints).

- `POST /services/collector/event` with `Authorization: Splunk <token>` (never the query-string token). Envelope: `time` (epoch seconds with fraction), `host`, `source`, `sourcetype`, `index`, `event`, and flat `fields`. Several events per request.
- Limits: Enterprise `max_content_length` about 800 MB, 5 MB per event; **Splunk Cloud's request limit is undocumented** (use ≤ 1 MB). Gzip: unverified.
- Errors: token, index and channel errors (400/401/403) are permanent configuration errors; 500, 503 and 429 are retryable.
- Cloud URLs: `http-inputs-<stack>.splunkcloud.com` (AWS, hyphen) or `http-inputs.<stack>.splunkcloud.com` (GCP, Azure), port 443; Enterprise port 8088 with TLS on by default.
- **CIM:** shell → Endpoint.Processes, files → Endpoint.Filesystem, web → Web, findings → Alerts. No CIM model fits MCP calls, approvals or policy decisions (only these models were checked). Sourcetype convention `vendor:product:technology`, so `helmlock:agent:action`, `helmlock:agent:finding`, `helmlock:agent:audit`.
- **Content:** a Splunk app (`props.conf`, `eventtypes.conf`, `tags.conf`, `savedsearches.conf`), optionally authored like Splunk's Apache-2.0 security_content YAML with `contentctl`.

### Microsoft Sentinel (Azure Monitor Logs Ingestion API, ASIM)

[Logs Ingestion API](https://learn.microsoft.com/en-us/azure/azure-monitor/logs/logs-ingestion-api-overview), [ASIM schemas](https://learn.microsoft.com/en-us/azure/sentinel/normalization-about-schemas), [Agent Event schema](https://learn.microsoft.com/en-us/azure/sentinel/normalization-schema-agent).

- `POST {endpoint}/dataCollectionRules/{immutableId}/streams/{Custom-…}?api-version=2023-01-01` with an Entra ID bearer token (client credentials; scope `https://monitor.azure.com/.default`; role Monitoring Metrics Publisher on the DCR). **A separate DCE is only needed for private link or DCRs created before 2024-03-31**; a `kind: Direct` DCR has its own ingestion endpoint. TLS 1.2+ required.
- Limits: **1 MB per call**, 64 KB per field, 2 GB and 12,000 requests per minute per DCR; gzip supported; 429 with `Retry-After`.
- **ASIM has an "Agent Event" schema (1.0.0, GA)** for "model invocations, tool usage, token consumption, thought processes, and communication between source and target agents", with a native table **`ASimAgentEventLogs`** that accepts the Ingestion API. It has no result, severity or action columns, so decisions and approvals go to **Audit Event** (`ASimAuditEventLogs`) and findings to **Alert Event** (`ASimAlertEventLogs`). Process, File and WebSession tables can additionally receive actions for existing ASIM content. (Microsoft's ingest-time normalization pages don't list the Agent and Alert tables yet, although the table reference marks them as accepting the API.)
- ASIM `EventVendor`/`EventProduct` values come from a Microsoft-maintained allow-list: a new product asks the Sentinel team for designators.
- **Content:** scheduled analytics rules (`Microsoft.SecurityInsights/alertRules`, ARM/Bicep, for Sentinel Repositories) or YAML for a Content Hub solution. Sentinel moves to the Defender portal only after 2027-03-31.

### Elastic

[ECS](https://www.elastic.co/docs/reference/ecs), [ECS gen_ai fields](https://www.elastic.co/docs/reference/ecs/ecs-gen_ai), [bulk API](https://www.elastic.co/docs/api/doc/elasticsearch/operation/operation-bulk), [rule import](https://www.elastic.co/docs/api/kibana/operation/operation-importrules).

- **ECS 9.5.0.** `gen_ai.*` (32 fields) has been beta since 9.1.0; no AI value in `event.category`. Findings use `event.kind: alert` (`signal` is reserved for Kibana), `rule.*`, `threat.*`; policy decisions fit `event.category: intrusion_detection` with `event.type` `allowed`/`denied`/`info`.
- **Ingest:** NDJSON `_bulk`; data streams accept only `create` (so a stable `_id` dedupes retries); stream names `logs-<dataset>-<namespace>`; `Authorization: ApiKey …`; 100 MB HTTP cap by default; always parse per-item results; retry 429 with backoff.
- **Content:** detection rules (query, EQL, ES|QL, threshold, new terms…) imported as NDJSON through `POST /api/detection_engine/rules/_import`. Elastic's own GenAI rules are **Elastic License v2**, so helmlock writes its own.

### Datadog

[Logs API](https://docs.datadoghq.com/api/latest/logs/), [sites](https://docs.datadoghq.com/getting_started/site/).

- `POST https://http-intake.logs.<site>/api/v2/logs` (nine sites, independent), `DD-API-KEY`, JSON array with reserved `message`, `ddsource`, `ddtags`, `hostname`, `service`, `status`.
- Limits: **5 MB per request, 1 MB per log, 1000 entries per array; logs older than 18 hours are rejected.** Retry 408, 429, 500, 503 only.
- Cloud SIEM rules: JSON through the API or Terraform; the pySigma backend can emit rules but maps no fields; some tiers need a security filter such as `source:helmlock`.

### syslog and CEF

[RFC 5424](https://www.rfc-editor.org/rfc/rfc5424.html), [RFC 5425](https://www.rfc-editor.org/rfc/rfc5425.html), [RFC 9662](https://www.rfc-editor.org/rfc/rfc9662.html), [CEF "Implementing ArcSight Common Event Format, Version 27"](https://www.microfocus.com/documentation/arcsight/arcsight-smartconnectors-25.1/pdfdoc/cef-implementation-standard/cef-implementation-standard.pdf) (July 2024 edition).

- RFC 5424: `<PRI>1 TIMESTAMP HOSTNAME APP-NAME PROCID MSGID [SD] MSG`, field caps 255/48/128/32, UTF-8 message with BOM. Receivers must accept 480 octets, should accept 2048.
- **Transport:** TLS on TCP 6514 with octet-counting framing (RFC 5425; RFC 9662 prefers TLS 1.3). Plain TCP framing (RFC 6587) is "Historic"; UDP (RFC 5426) is lossy and spoofable.
- Custom structured-data ids need an **IANA private enterprise number** (`name@<PEN>`; 32473 is for documentation only).
- **CEF:** emit `CEF:0` (QRadar supports only that). Header fields capped (vendor and product 63, name 512); escape `|` and `\` in the header, `=`, `\` and newlines in extensions; severity 0–10. **No command-line key**: use `cs1` with `cs1Label`. `msg` max 1023, `cs*` max 4000. Sentinel (through its AMA CEF connector), QRadar, ArcSight, Splunk and Elastic all ingest CEF over syslog.

### OTLP logs

[OTLP spec](https://opentelemetry.io/docs/specs/otlp/), [logs data model](https://opentelemetry.io/docs/specs/otel/logs/data-model/), [GenAI semantic conventions](https://github.com/open-telemetry/semantic-conventions-genai).

- `POST /v1/logs` (protobuf or JSON, gzip); retry 408, 429, 502, 503, 504.
- LogRecord: time, observed time, severity, body, attributes, trace and span ids, and the event name in its own `EventName` field.
- **GenAI conventions** moved to their own repository (first release v0.1.0, November 2026), all still "Development".
- **Security:** only `security_rule.*` exists (Development). Nothing for policy decisions, approvals or integrity checks, so those use a `helmlock.*` namespace.

### S3 and Amazon Security Lake

- **Archive:** NDJSON.gz under time-partitioned keys (`…/dt=YYYY-MM-DD/hour=HH/<device>.<seq-range>.ndjson.gz`), idempotent with conditional writes. Splunk (SQS-based S3 input), Elastic (`aws-s3` input with SQS) and Datadog (Forwarder Lambda) can pull it; **Sentinel's S3 connector takes only AWS formats.**
- **Security Lake custom sources** need **Apache Parquet** with **OCSF 1.3 or earlier**, one event class per source, under `/ext/<source>/region=…/accountId=…/eventDay=…/`. That means a Parquet writer (new dependencies) and an OCSF 1.3 projection.

### Webhooks

[Standard Webhooks](https://github.com/standard-webhooks/standard-webhooks) spec v1.0.0 (Apache-2.0): `webhook-id`, `webhook-timestamp`, `webhook-signature: v1,<base64 HMAC-SHA256 of id.timestamp.body>`, `whsec_` secrets, several signatures for rotation, an Ed25519 option, retries over days, `410` disables the endpoint. helmlock's team server today signs `timestamp.body` (hex, Stripe-style) and tries three times; adding the Standard headers (with the event id) is cheap.

### Summary

| Target | Transport, auth | Limits | Delivery | Format to map to |
|---|---|---|---|---|
| Splunk HEC | HTTPS, `Splunk <token>` | ≤ 1 MB batches (Cloud undocumented), 5 MB/event | 200 = received | CIM Endpoint, Web, Alerts; `helmlock:agent:*` |
| Sentinel | HTTPS, Entra OAuth | 1 MB/call, 64 KB/field | 204, 429 `Retry-After` | ASIM Agent, Alert, Audit Event |
| Elastic | HTTPS `_bulk`, `ApiKey` | 100 MB/request | per-item status | ECS 9.5 (+ `gen_ai.*` beta) |
| Datadog | HTTPS, `DD-API-KEY` | 5 MB, 1000 entries, 1 MB/log, 18 h max age | 202 | reserved attributes + `helmlock.*` |
| syslog / CEF | TLS 6514, mutual TLS | 2048+ octets; CEF field caps | none | RFC 5424 SD, `CEF:0` |
| OCSF | file or HTTP | — | — | OCSF 1.10 (1.8 option) |
| S3 | SigV4 | — | conditional writes | NDJSON.gz; Security Lake needs Parquet + OCSF ≤ 1.3 |
| OTLP | HTTP `/v1/logs` | 64 MiB recommended | retry 408/429/5xx | LogRecord + `security_rule.*` + `helmlock.*` |
| Webhook | HTTPS, HMAC | ~20 KB suggested | 2xx only | Standard Webhooks |

---

## 5. OCSF

Sources: [ocsf-schema releases](https://github.com/ocsf/ocsf-schema/releases), [CHANGELOG](https://github.com/ocsf/ocsf-schema/blob/main/CHANGELOG.md), [schema.ocsf.io](https://schema.ocsf.io), [security_control profile](https://github.com/ocsf/ocsf-schema/blob/1.10/profiles/security_control.json), [ai_operation profile](https://github.com/ocsf/ocsf-schema/blob/1.10/profiles/ai_operation.json).

### Versions

- **1.8.0 released 2026-03-18**; 1.9.0 on 2026-08-03; **1.10.0 (latest) on 2026-11-20**; 1.11.0 in development. Apache-2.0.
- **No AI-specific class is released.** A draft **"AI Agent Activity" (6009)** is open as [PR #1856](https://github.com/ocsf/ocsf-schema/pull/1856), with activities that mirror coding-agent hooks (session start/end, subagent start/stop, user prompt submit, permission request, tool use, stop, compact). Watch it; don't emit it yet.

### The `ai_operation` profile and AI objects

| Attribute | Added | Meaning |
|---|---|---|
| `ai_model` | **1.8.0** | The model (provider, name, version) |
| `message_context` | **1.8.0** | Session or conversation, role, tokens; `prompt_text`/`response_text` from 1.9 |
| `ai_agent` | 1.9.0 | The agent (uid, per-run instance uid, name, version, model). Distinct from `agent`, which means a security sensor. |
| `delegation` | 1.9.0 | The authority the action ran under |
| `ai_capability` | 1.10.0 | The tool, resource or prompt invoked: MCP or built-in, transport, server, read-only/destructive hints, schema and description fingerprints |
| `ai_status` | 1.10.0 | Stop reason and **`permission_result_id`** (Allowed, Denied) |

In 1.8 the profile applies to Process Activity (1007), API Activity (6003) and Datastore Activity (6005); from 1.9 to the System, Network, Application and IAM base classes. Not to Findings yet ([PR #1855](https://github.com/ocsf/ocsf-schema/pull/1855)).

**Signed records (1.9):** the `record_integrity` profile adds `attestation_list[]` (fingerprint over a canonical serialization, signatures, `prev_event`, `chain_uid`). JCS is a listed serialization, but **Ed25519 isn't a listed algorithm**, so it goes in as "Other".

### Base rules

`type_uid = class_uid × 100 + activity_id`; required `activity_id`, `category_uid`, `class_uid`, `type_uid`, `severity_id`, `time` (epoch ms), `metadata` (`product` is the originating producer, `version` is the OCSF version); enums are integers with string siblings, 0 Unknown, 99 Other; `unmapped` is discouraged for native producers, who should extend the schema.

### Decisions

OCSF puts a control's decision on the **activity event itself** (the `security_control` profile: `action_id`, `disposition_id`, `firewall_rule`, `policy`, `authorizations`), not in a separate class. `action_id`: 1 Allowed, 2 Denied, 3 Observed, 4 Modified. `disposition_id` (identical in 1.8 and 1.10): 1 Allowed, 2 Blocked, 8 Approved, 14 Delayed, 15 Detected, 17 Logged, 19 Alert, 25 Rejected, 26 Unauthorized, among others. There is **no "pending approval"** value.

### Mapping helmlock to OCSF

| helmlock event | Class | Activity | Decision fields |
|---|---|---|---|
| shell command | Process Activity (1007) | 1 Launch | `action_id`/`disposition_id` |
| file read | File System Activity (1001) | 2 Read | same |
| file write or edit | File System Activity (1001) | 1 Create / 3 Update / 4 Delete | same |
| web fetch | HTTP Activity (4002) | 3 Get / 6 Post | same |
| MCP call | API Activity (6003) | by behavior (1.10 adds List) | same, plus `ai_status.permission_result_id`; `ai_capability` |
| prompt | API Activity (6003) | 99 Other "User Prompt Submit" | — (no released class) |
| decision: allow / block | the action's class | the action's activity | 1 / 1 Allowed; 2 / 2 Blocked |
| decision: ask (pending) | the action's class | the action's activity | 99 "Step-Up" / **14 Delayed** |
| decision: warn, guide, observe | the action's class | the action's activity | 3 Observed / 15 Detected or 19 Alert |
| approval granted / denied / timed out | follow-up event, same `correlation_uid` | the action's activity | 1 / 8 Approved; 2 / 25 Rejected; 2 / 2 Blocked |
| finding | Detection Finding (2004) | 1 Create | 15 Detected (observe) or 2 Blocked (enforced); `is_alert` |
| ledger break | Detection Finding (2004) + Event Log Activity (1008) | 1 Create; 1 Clear / 2 Delete | `is_alert` |
| hook removed | Application Lifecycle (6002) + Detection Finding | 2 Remove / 7 Disable | `is_alert` |

### Who consumes OCSF

- **Amazon Security Lake:** native, but custom sources only **OCSF ≤ 1.3**, Parquet, one class per source.
- **Splunk:** through the OCSF-CIM add-on (core classes; Detection Finding not listed) and Edge/Ingest Processor conversion.
- **Sentinel:** no native OCSF; it uses ASIM.
- **Elastic:** a Security Lake integration that follows OCSF 1.1.0.
- So the consumers lag the AI additions by several versions. Emit the native formats where they exist (ASIM, ECS, CIM) and OCSF for file, HTTP and S3 pipelines.

---

## 6. Sigma

Sources: [Sigma specification](https://github.com/SigmaHQ/sigma-specification), [pySigma](https://github.com/SigmaHQ/pySigma), [sigma-cli](https://github.com/SigmaHQ/sigma-cli), [plugin directory](https://github.com/SigmaHQ/pySigma-plugin-directory).

- **Spec v2.1.0** (2025); no newer release. Rule fields: `title` and `logsource` and `detection` (with `condition`) mandatory; `id` (UUIDv4), `status`, `description`, `license` (SPDX), `author`, `references`, `date`, `modified`, `tags`, `falsepositives`, `level`, `fields` optional. Modifiers include `contains`, `startswith`, `endswith`, `re`, `base64`, `cidr`, `exists`, `neq`, and in 2.1 time modifiers.
- **Correlation rules** are part of the spec since 2.0: `event_count`, `value_count`, `temporal`, `temporal_ordered`, and in 2.1 `value_sum`, `value_avg`, `value_percentile`, with `group-by` and `timespan`. The Splunk and Elasticsearch backends convert `event_count`, `value_count` and `temporal`; the Kusto backend declares no correlation support. **Filters** (meta rules) apply environment tuning across rules.
- **A custom log source is allowed** ("Sigma does not restrict what a Sigma logsource can be defined as"); the taxonomy only governs rules shared in SigmaHQ's repository. For helmlock: `product: helmlock`, `category` per event type (reusing generic categories like `process_creation` and `file_access` where the meaning matches), `service: <agent>`.
- **Field mapping** is done with pySigma processing pipelines (field renames, conditions such as the product, the Kusto target table). An OCSF pipeline exists but is pre-release and covers only generic categories.
- **Backends (all "stable"):** Splunk (`pysigma-backend-splunk`: SPL, `savedsearches.conf`, CIM data models), Kusto (Sentinel ASIM, Defender XDR, Azure Monitor), Elasticsearch (Lucene, EQL, ES|QL, Kibana and SIEM-rule NDJSON). The tooling is LGPL-2.1/3.0, which is fine for CI and developer use; it is never linked into helmlock.
- **Licensing:** the spec is public domain, so **original helmlock rules can be Apache-2.0** (`license: Apache-2.0`). SigmaHQ's rules are under the Detection Rule License 1.1 (attribution conditions); nothing is copied from them.
- **Testing:** `sigma check` validates; **`sigma match`** (sigma-cli 4.1.0, 2026-11-29) runs rules directly against JSONL events with a pipeline and `--fail-on-match` for CI; SigmaHQ's own regression harness uses per-rule sample events. **rsigma** (Rust, MIT, pre-1.0) is an in-process alternative, but would be a new dependency.
