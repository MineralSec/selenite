# Decisions

Choices not covered by the original brief. Newest last. Each entry: decision, why, alternatives.

1. **Ledger hashes observations, not merged events.** Each source observation (transcript line, hook payload) is appended to the hash chain; the `events` table is a mutable materialized view merged by dedupe key. Merging never invalidates `verify`.
2. **Raw source lines stored as zstd blobs at ingest.** Claude Code deletes old transcripts (`cleanupPeriodDays`); replay and `verify` must not depend on source files surviving.
3. **Secrets at rest: raw content only in blobs.** Previews and FTS rows are redacted before storage; "reveal" reads blobs locally.
4. **FTS5 trigram tokenizer.** Developers search substrings (`.env`, `id_rsa`, `rm -rf`) that unicode61 tokenization splits apart. Cost: larger index (measured in the benchmark); queries need ≥3 chars.
5. **Auth: per-launch token exchanged for an HttpOnly SameSite=Strict cookie.** Strips the token from the URL/history and works with EventSource (which can't set headers). Host/Origin checks on top.
6. **Hook writes to a per-session append-only spool file, installed with `"async": true`.** No DB locks or network in the agent's path; always exits 0.
7. **OTLP receiver deferred out of v0.1** (roadmap). `setup claude-code` installs the hook only and never touches OTEL settings.
8. **Shell parsing with brush-parser** (pure Rust, no C toolchain) plus a PowerShell tokenizer, with regex fallback when parsing fails.
9. **Product name is a single constant** plus Cargo/npm metadata; `blackbox` is likely taken on crates.io/npm — pick the published name before release.
10. **Exit codes are best-effort.** Claude Code transcripts have no exit-code field; it is parsed from the "Exit code N" prefix of tool_result text and labeled as such.
11. **Hand-rolled migrator on `PRAGMA user_version`** instead of refinery/sqlx. About 30 lines, forward-only, one transaction per migration, and it refuses databases newer than the build.
12. **SQLite `STRICT` tables and integer-ms timestamps.** Type errors surface early, and sorting and range filters stay cheap.
13. **Tool invocations are two events** (call + `tool_result`, linked by `parent_id`), matching the audit-trail draft's tool_call/tool_response. The UI joins them into one card.
14. **Event ids are 128-bit truncated SHA-256 of the dedupe key.** They are deterministic, so re-import and multi-source arrival are idempotent.
15. **Windows data-dir ACL is set with the built-in `icacls`, using the SID from `whoami /user`.** That keeps `forbid(unsafe_code)` and avoids pulling in a Win32 bindings crate. Inheritance is removed, and the current user gets full control, inherited by children.
16. **The ledger has UPDATE/DELETE-blocking triggers.** This guards against accidental mutation only. It is not a security boundary; `verify` is the real check.
17. **Lint bans `dangerouslySetInnerHTML` and `innerHTML` assignment** across the web app, since the UI renders hostile content.
18. **Web uses one `tsconfig.json` with `tsc --noEmit`** rather than project references. It's simpler, and Vite does the actual build.

## Dev environment (before M2)

19. **All development runs in a dev container** (`.devcontainer/`, adapted from Anthropic's reference Claude Code container). The product never depends on it, and CI builds and installs natively on Linux, macOS and Windows without Docker. See `docs/dev-environment.md`.
20. **Node 24 LTS, not Node 20.** Node 20 reached end-of-life on 2026-04-30. Node 24 is supported until 2028-04 and still bundles corepack (Node 25+ doesn't), so pnpm is installed through corepack as requested.
21. **pnpm 12, pinned with a hash in `packageManager`.** Settings live in `web/pnpm-workspace.yaml`:
    - `minimumReleaseAge: 4320` (3 days, strict).
    - `trustPolicy: no-downgrade`.
    - `blockExoticSubdeps: true`.
    - `strictDepBuilds: true`.

    pnpm 11 removed `onlyBuiltDependencies`, so build scripts are controlled with the `allowBuilds` map. **No package is allowed to run build scripts.** `esbuild` and `@tailwindcss/oxide` are listed as `false` explicitly: both deliver their native binaries through optionalDependencies, so their postinstall scripts aren't needed. Allowlisting a package later requires an entry here explaining why.
22. **The Compose-based dev container uses a host-side `initializeCommand`** (`host-init.sh`). A plain `devcontainer.json` bind mount fails container creation when the source folder is missing. Compose can read the source path from a generated `.env`, so a missing transcripts folder falls back to an empty placeholder with a warning instead of failing.
23. **Firewall from a root entrypoint, with no sudo.** The reference container gives its user a sudoers entry for the firewall script. Here, the container starts as root only to apply the firewall and fix volume ownership, then the user attaches as `dev`, who has no sudo, no capabilities and `no-new-privileges`. If the firewall fails, the container stops.
24. **Firewall is stricter than the reference.**
    - No outbound TCP 22 to any host, and no blanket host /24.
    - Allowlisted hosts are reachable on 443/80 only, and DNS only to the configured resolver.
    - IPv6 is default-deny.
    - The allowlist is baked into the image, so widening it needs a rebuild.
    - VS Code marketplace and server hosts are allowlisted (VS Code can't install extensions without them) and flagged as removable.
25. **No telemetry from the container.** `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` and `DISABLE_AUTOUPDATER=1`, so the allowlist needs no telemetry or update hosts. Claude Code is pinned and upgraded by rebuilding.
26. **`BLACKBOX_CLAUDE_DIR` is an optional override for the importer.** The default is the normal Claude Code directory: `~/.claude` on macOS and Linux, `%USERPROFILE%\.claude` on Windows, using the `directories` crate's home dir. The importer reads `<dir>/projects`. It's implemented in M2. The container sets it to `/host-claude`, the read-only mount.
27. **`BLACKBOX_IN_CONTAINER` is a dev-only gate.** It is read only by `CLAUDE.md` rules and dev scripts, never by product code. A CI job fails if it appears in `crates/` or `web/src/`.
28. **GitHub Actions are pinned to full commit SHAs.** Annotated tags are resolved to the commit they point to. Dependabot updates the SHAs for cargo, npm/pnpm and actions weekly, with a 3-day cooldown that matches `minimumReleaseAge`.
29. **`cargo audit` in addition to `cargo-deny`.** The two overlap on RustSec advisories, but `cargo audit` is the reference implementation, and it's cheap to run both.
30. **pnpm store and `node_modules` sit on separate volumes**, so pnpm copies files rather than hard-linking them. This is slightly slower on a fresh install and harmless otherwise.
31. **`lucide-react@1.84.0` is exempt from the 3-day `minimumReleaseAge`** (`minimumReleaseAgeExclude` in `web/pnpm-workspace.yaml`). The user approved it during the first container install, because the version pinned in `package.json` was younger than 3 days. The exemption names that one exact version, so later releases still wait out the cooldown. Delete the entry once 1.84.0 is more than 3 days old, or on the next lucide bump.
32. **Host transcripts in the dev container are opt-in, and the firewall is configurable for Codespaces.** The repo is going public, so it must contain no personal paths, and the container must work for anyone, including in GitHub Codespaces.
    - By default `/host-claude/projects` is an empty placeholder.
    - You opt in with `BLACKBOX_HOST_CLAUDE_PROJECTS`, either as a host env var or in the git-ignored `.devcontainer/local.env`. `host-init.sh` parses `KEY=value` lines from that file and never sources it.
    - `BLACKBOX_FIREWALL=on|off` defaults to `on` locally and `off` in Codespaces. Codespaces' tunnel and service hosts are wildcard domains that a DNS-resolved IP allowlist can't cover, and the firewall fails closed. The setting is detected twice: by `host-init.sh` on the VM, and by `container-init.sh` (`auto`) in case `.env` is missing. `post-create.sh` always reports the state.
    - Running with the firewall forced `on` in Codespaces is untested.

## M2: Claude Code transcript adapter

33. **RFC 3339 parsing is hand-rolled** (`core::time`, about 60 lines with tests) instead of adding `chrono` or `time`. The only timestamps parsed are RFC 3339 strings, and converting them to epoch ms is days-from-civil arithmetic.
34. **`zstd` with `default-features = false`** for blob compression. The pure-Rust encoder (`ruzstd`) is immature, and legacy-format decoding isn't needed. Blobs fall back to `raw` when compression doesn't shrink them.
35. **`notify` 8.2, not 9.** notify 9 needs Rust 1.91, above the workspace MSRV of 1.85. Polling every 5 s runs alongside notifications, because notifications don't fire on some mounts (WSL drvfs, bind mounts, network shares, exhausted inotify watches), and unchanged files are skipped cheaply by size and mtime.
36. **Previews are redacted first, then truncated** (`core::preview::make_preview`, 4 KiB at a UTF-8 boundary). A secret straddling the cut is still seen whole by the M6 engine. Until M6, `redact` passes text through unchanged, but every preview already goes through it. File-change JSON is redacted but not truncated, because cut JSON is unreadable and its size is bounded by the diff.
37. **The store assigns `seq`** (session-monotonic, ingest order) on first insert. Adapters can't know a session-wide order, because a session spans the main transcript and subagent files. Display order is `(timestamp, seq)`.
38. **Token usage is stored once per API message** (`message_usage` table, migration 0002), and session totals are recomputed as sums. Claude Code repeats a message's usage on every line of that message, and sums over deduplicated rows keep re-imports idempotent.
39. **Skipped record types produce no observation** and aren't retained as blobs: `api-request-blob`, `file-history-*`, `attachment` and the others listed in the adapter. They are large, duplicative or internal. Only records that yield events or session metadata are kept raw.
40. **The `Prompt` dedupe key is used only for main-thread prompts.** Real subagent transcripts reuse the parent prompt's `promptId` for the subagent's task prompt, which would otherwise collapse into the parent prompt. Subagent and sidechain prompts use the record key.
41. **Spilled outputs are found by file name only.** `persistedOutputPath` is an absolute path on the machine that wrote it, possibly another OS. Only its last component is used, it's looked up in the session's own `tool-results/`, `..` is rejected, and the file is capped at 64 MiB.
42. **Events and the file cursor commit in one transaction**, every 10k lines inside huge files. Mid-file cursors are marked (`mtime_ms = -1`), so a crash never makes a half-read file look unchanged.
43. **FTS rows are deferred to M7 and ledger rows to M5.** FTS writes need real redaction (M6) and must not duplicate on rescan. M5 can backfill the ledger from the raw blobs that M2 already retains.

## M3: local read API

44. **axum with only `http1`, `json`, `query` and `tokio`; tokio with only `rt`, `net` and `sync`.** The server runs a current-thread runtime on its own OS thread, so the CLI (import and watcher) stays synchronous. Each SQLite read gets a fresh read-only connection on the blocking pool. WAL keeps readers from blocking the ingest writer, and opening a connection is cheap next to an HTTP request.
45. **The UI is embedded by a ~40-line `build.rs` (`include_bytes!` table), not `rust-embed`.** That's no proc macro, and a missing `web/dist` (Rust-only CI jobs) still compiles and serves a "UI not built" page instead of failing. Release builds must run `pnpm -C web build` first (M9 packaging).
46. **The login token and the session cookie are separate random values** (`getrandom`, 256 bits each), compared in constant time. The token stays valid for the life of the process, so re-opening the link works. It never appears in the cookie, and the redirect removes it from the address bar. The cookie name includes the port, because browsers don't scope cookies by port and two instances must not clobber each other.
47. **Cross-site defense in depth:** an exact `Host` allowlist (DNS rebinding), a present `Origin` must match, `Sec-Fetch-Site: cross-site` is refused, `SameSite=Strict`, and GET/HEAD only. Each check is cheap, and none relies on the others.
48. **The browser is opened without a shell and without the `open` crate:** `open` (macOS), `xdg-open` (Linux) and `rundll32 url.dll,FileProtocolHandler` (Windows). The URL is generated by us and contains only `[0-9a-z:/.?=]`. If opening fails, the link is still printed.

## M4: UI (sessions list and replay)

49. **Three UI dependencies: `@tanstack/react-query` (caching, loading and error states, invalidation for M7 live mode; no dependencies of its own), `@tanstack/react-virtual` (sessions and timelines can run to thousands of variable-height rows), and `react-markdown`** (assistant markdown rendered to React elements, with no raw-HTML path). react-markdown brings about 75 transitive packages (unified/micromark), which is the price of safe markdown without `innerHTML`. Raw HTML in markdown is dropped (`skipHtml`). Only `http(s)` links are clickable (new tab, `noopener noreferrer`), and images are never loaded; they render as links.
50. **No `react-router`; a ~45-line history-API router** (`lib/router.ts` + `components/Link.tsx`). The app has two routes today and a handful in M7. **No `jsdiff`:** Claude Code already records structured hunks, and diffs are rendered from those.
51. **`react-hooks/incompatible-library` is suppressed per call for `useVirtualizer`**, with a reason. TanStack Virtual returns functions the React Compiler can't memoize, and this build doesn't use the React Compiler.
52. **Tests fake layout in jsdom** (`src/test/setup.ts`). Scroll containers (`role=list|feed`) report a 2000px viewport through `clientHeight`, and rows are 40px through `offsetHeight`; a no-op `ResizeObserver` is installed. Virtualized lists then render deterministically. Real layout is covered by Playwright in M7.

## M5: tamper-evident ledger

53. **JCS (RFC 8785) is hand-rolled and restricted** (`core::jcs`). Ledger records and checkpoints contain only strings, integers up to 2^53, booleans, null, arrays and objects. Keys are sorted by UTF-16 code units, and strings use the ECMAScript escapes. Non-integer numbers are rejected instead of risking an inexact ECMAScript number serialization, which is the hard part of RFC 8785 and isn't needed.
54. **The ledger chains each distinct raw record once**, keyed by its raw-blob hash (indexed column, migration 0003). Rescans and re-imports are idempotent. Migration 0003 clears the ingest cursors, so the next import re-reads files and chains records ingested before the ledger existed. Source files Claude Code already deleted can't be backfilled.
55. **Checkpoint policy:**
    - at the first commit into an empty ledger;
    - then every 1000 records, or 10 minutes with new records;
    - always at the end of `blackbox import`.

    `verify` reports how many records the latest checkpoint doesn't cover yet, because deleting those can't be detected locally.
56. **The signing key is a 32-byte seed** (hex) in `checkpoint-signing.key` next to the database.
    - It is created with mode 0600 atomically on Unix; on Windows the ACL is protected before the secret is written.
    - Its public key is recorded in `meta` on first use, and a replaced key file is refused or reported.
    - The threat model is stated plainly in docs: a local key doesn't stop someone with full control of the machine. Checkpoints carry `witnesses[]` for future external anchoring.
57. **`ed25519-dalek` 3 with default features.** Seeds come from `getrandom`, so its `rand_core` feature isn't needed. **No `proptest`:** the chain tests are *exhaustive* over a 25-record chain (every edit, re-hashed edit, non-canonical rewrite, deletion, and adjacent swap including renumbered ones). That's stronger than sampling and adds no dependency.

## After M5

58. **The Windows data-dir ACL is "protected, private", not "exactly one entry"** (refines #15). After `/inheritance:r` and the user's grant, broad groups (Everyone, Authenticated Users, Users, Guests, CREATOR OWNER) are explicitly removed. Explicit SYSTEM and Administrators entries, which Windows adds from the process's default DACL when nothing is inherited (as on CI runners), are allowed: both can take ownership of any file anyway, and OpenSSH applies the same rule to private keys. The test reads the SDDL (`icacls /save`, raw SIDs), so it doesn't depend on the display language.
59. **Dependabot ignores major bumps of `@types/node`.** The types must match the Node major the project targets (24, per `engines`), otherwise code can type-check against APIs that don't exist at runtime. Moving to a new Node major is a deliberate change (Dockerfile, `engines`, CI and `@types/node` together), not an automatic PR.

## M6: risk engine and redaction

60. **A hand-rolled shell lexer replaces brush-parser** (supersedes part of #8). brush-parser 0.5 needs Rust 1.88 (above MSRV 1.85), parses far more bash than the rules need, and doesn't handle PowerShell. `core::shell` (about 250 lines, tested):
    - splits a command line into simple commands at `; && || | &`, newlines, parentheses and braces, which also covers subshells, `$(…)` and PowerShell script blocks;
    - removes quotes with POSIX or PowerShell rules (PowerShell keeps backslashes, for Windows paths);
    - strips wrappers (`sudo`, `env A=1`, `xargs`, …);
    - never fails.
61. **New dependencies:**
    - `regex`: rule patterns are user-editable, and matching runs over hostile text. Its linear-time guarantee rules out catastrophic backtracking.
    - `toml` (parse and serde only): the plan specifies TOML rule files.
62. **Redaction:**
    - It's pattern-based: PEM private keys (including ones cut off by truncation), AWS key ids and secrets, GitHub, Anthropic, OpenAI, Slack, Google and Stripe keys, JWTs, `Authorization` headers, bearer tokens, and passwords in URLs.
    - `.env`-style `UPPER_SECRET=value` values are always redacted. Code-style `password = "…"` values are redacted only when they contain a digit and are 8+ characters, so `token: String` stays readable.
    - Matches become `[REDACTED:<kind>]`, keeping harmless context (header names, the URL's user).
    - It runs before truncation, on every preview and on risk-rule evidence. Raw content is untouched in blobs.
    - When `REDACTION_VERSION` changes, opening the store re-redacts stored previews; truncated ones are rebuilt from their full blob.
63. **Risk engine:**
    - **Rules:** built-in rules are in `crates/core/rules/default.toml`. An optional `rules.toml` in the data directory can add rules, override them (same `id`) or disable them (`disable = […]`). A broken rules file stops startup with a precise error instead of being silently ignored.
    - **Matching:** command, path, URL and outside-project conditions are checked within one simple command or one tool call, so separate commands can't combine into a false match.
    - **"Outside the project" is conservative.** An unknown project or an unexpandable variable counts as inside, so the engine never invents a critical finding. `~`, `$HOME` and `%USERPROFILE%` are expanded using the home directory implied by the project path.
    - **"First seen" rules** (new domain, new MCP server) use `seen_entities`.
    - **Evidence:** each tag's explanation ends with the matched evidence, redacted and clipped to 160 characters.
    - **When tagging runs:** at write time for new events. When the effective rules change (a fingerprint over the engine version, built-in rules and user rules), opening the store drops all tags and first-seen state and re-tags every event in time order.
64. **OWASP Agentic Top 10 ids are attached but unverified** (the user chose this, 2026-12-02). The rules file, API docs and UI all say "(unverified)". Check them against the official list before release.
65. **`gh` (GitHub CLI) is in the dev container**, pinned (2.106.0) and sha256-verified like Node and Rust, but never logged in by default. The user opts in with a fine-grained, single-repo token (Actions read, Pull requests read and write) so an agent can read CI and manage PRs. The token isn't kept in a volume, so a rebuild removes it. `api.github.com` was already allowlisted.

## M7a: search, risk feed, files view, live updates, command palette

66. **Search indexes redacted preview columns only.**
    - One SQL expression builds each FTS row (tool name, file path, text, input and output previews), both at ingest (new events) and for full rebuilds.
    - The index is rebuilt on start when `FTS_VERSION` changes or after a re-redaction, which also backfills existing databases.
    - Highlights use private-use marker characters, stripped from indexed text so content can't forge them. The API returns `{text, hit}` segments, so no client ever renders markup.
67. **The query language is small and forgiving.**
    - Free-text terms need 3 or more characters, because trigram substring matching works from 3; all terms are required. Quoted phrases work.
    - Filters: `tool:` (`*` globs), `kind:` (aliases like `shell` or `edit`), `path:` (file paths and shell commands), `risk:` (`any`, a minimum level, or a rule-id prefix), `project:`, `session:`, `after:`/`before:`.
    - Unknown `key:value` tokens are plain text, since URLs contain colons. Errors say what to fix (HTTP 400, CLI exit code 2).
    - Results are newest first.
68. **Live updates are Server-Sent Events backed by polling a change token** (max event rowid, tag count and latest session update) once a second. That covers an importer in the same process (`up`) or another one (`blackbox import`) with no cross-process signaling. The stream is behind the same cookie and Origin guards. `futures-util` (already in the tree via axum) provides the stream, and tokio gained its `time` feature. **The server runtime must enable timers.** The first version didn't; the in-process test missed it and a real-socket test now covers it.
69. **`blackbox search` makes transcript text terminal-safe:** every control character (including ESC and BEL) becomes a space before printing. Highlighting is ANSI bold only when stdout is a TTY, and `[brackets]` otherwise. Exit codes are 0 (matches), 1 (none) and 2 (bad query), like grep.
70. **Command palette and deep links are hand-rolled** (about 150 lines; no cmdk or dialog library). Deep links are `/sessions/:id?event=<event id>`: the replay starts on the item containing that event, even inside a subagent, and scrolls to it.

## M7b: export and browser tests

71. **The HTML export is one self-contained file under a hash-based CSP.**
    - A second Vite build (library mode, IIFE) produces exactly `export.js` and `export.css`. They're embedded in the binary and inlined into each export.
    - The CSP is `default-src 'none'`, and the inline script and style are allowed only by SHA-256 hash: no `unsafe-inline`, and nothing loadable.
    - Session data sits in an inert `<script type="application/json">` with `<`, `>`, `&` and U+2028/2029 escaped, so content can't close the element.
    - The bundle has no `fetch` or `EventSource`. Opened offline, it makes no requests (checked by Playwright).
    - No `vite-plugin-singlefile` and no base64 crate: about 15 lines of base64 for the hashes.
72. **Markdown exports put every transcript string inside code:** fenced blocks or inline code, with fences longer than any backtick run in the content. A Markdown renderer can't be made to render content as HTML or links, at the cost of losing the assistant's formatting.
73. **`--no-redact` is JSON-only and CLI-only.** It adds each event's raw source record. The file is created owner-only (0600 on Unix, private ACL on Windows), and the CLI says "NOT redacted". The UI and API export endpoint only offer redacted exports.
74. **Playwright e2e runs in CI only** (an `e2e` job: build the binary with the embedded UI, install Chromium, run against a real `blackbox up` on synthetic fixtures). Browser downloads aren't allowlisted in the dev container. The tests cover sign-in, the token leaving the address bar, Host refusal, replay and keyboard, search, live updates, and the HTML export opening offline with no console or CSP errors and no network requests.

## M8: hook, cross-source merge, setup, doctor

75. **MSRV is now 1.89, for std's `File::try_lock`** (stable since 1.89), instead of adding `fs4` or `fd-lock`. The container pins 1.100 and CI uses stable. Side effect: clippy now suggests let-chains, which are available from 1.88.
76. **The hook spools; it never ingests.**
    - Each payload becomes one line, `{"v":1,"received_at":ms,"payload":…}` (non-JSON input is kept as text), in `spool/<session_id>.jsonl`. The name keeps only `[A-Za-z0-9_-]`, so a payload can't choose another path, and the file is mode 0600.
    - One `write_all` goes to an append handle, under `try_lock` retried until the 1.5 s deadline; on timeout the line is written anyway.
    - Stdin is read in a thread and capped at 16 MiB. A payload that hasn't fully arrived by the deadline isn't spooled.
    - The hook prints nothing, silences the panic hook, `catch_unwind`s everything, and always exits 0. Measured: a stdin that never closes returns in about 1.5 s.
    - `setup` installs it for SessionStart, UserPromptSubmit, Pre/PostToolUse, PostToolUseFailure, Stop and SessionEnd, as an `async` hook with a 5 s timeout.
77. **Cross-source merge fills blanks; it never overwrites.**
    - An event already stored gets a new source's view only when that source is new to it (rescans stay no-ops). Each empty column is filled (output and exit-code fields move as groups), and `sources` becomes the sorted union.
    - `seq`, `ts` and the raw record stay those of the first observation. The ledger chains every observation from every source.
    - After a merge, the rules are re-evaluated on the *merged* row. Tags only accumulate and `risk_max` only rises, so a "first time seen" finding isn't lost on re-evaluation.
    - Hooks usually arrive first (live mode); the transcript fills in model, text and subagent links later.
78. **`setup claude-code` edits only its own entries.**
    - It targets `$CLAUDE_CONFIG_DIR/settings.json` or `~/.claude/settings.json` (or `--settings`), never `BLACKBOX_CLAUDE_DIR`, which is an import source.
    - It recognizes its entries by command (`…/blackbox[.exe] hook`): stale paths are replaced, other hooks and settings (OTEL included) are untouched, and emptied containers are dropped.
    - It refuses invalid JSON, takes a timestamped backup before any change, and writes atomically (temporary file, then rename). It supports `--dry-run` and `--remove`, and re-running is a no-op.
    - The hook command is this binary's absolute path, quoted. On Windows the verbatim `\\?\` prefix from `canonicalize` is dropped, because many shells can't execute it.
79. **`serde_json` with `preserve_order`** (adds `indexmap` and `hashbrown`), so `setup` keeps the user's `settings.json` keys in their order instead of alphabetizing them. Workspace-wide effect: only JSON snapshot key order changed (verified identical content). JCS canonicalization sorts keys itself, so ledger hashes are unaffected.
80. **`doctor`:** data-dir privacy (Unix modes; on Windows, a pointer to `icacls`), the database and last ingest per source (from the ledger), the transcripts dir, the hook installed for every event, the hook command pointing at an existing executable and at *this* binary, and any spool backlog. Warnings explain; only real problems give exit code 1. A missing hook is just a warning, since transcripts work without it.

## Naming

81. **`blackbox` stays the working name until the maintainers choose the final one.** The rename will cover everything (command, UI, docs, data directory, environment variables), done in one commit by following `docs/RENAMING.md`. That includes keeping `setup` able to recognize and replace old hook entries, and telling existing users how to move their data directory. Packaging (M9) uses the working name as a placeholder and publishes nothing.
82. **The product is now `glassbox` (command, UI, data directory, `GLASSBOX_*` variables), published as `glassbox-agent`** (2026-12-03). The bare name is taken on both crates.io and npm, the npm one by a tool in the same niche, so the package name differs from the command, which is a common pattern. Crates are `glassbox-agent` (the CLI, with binary `glassbox`) and `glassbox-{core,ingest,store,server}`; all were free on 2026-12-03, but none is reserved until published.
    - **Compatibility with the working name:** `setup`/`doctor` recognize old `blackbox hook` commands, and a leftover `blackbox` data directory is reported with move instructions (never moved automatically). A carried-over `blackbox.db` is used as is.
    - **Not renamed on purpose:** the GitHub repo (only the maintainers can rename it), and the dev container's compose project and workspace path (renaming them would orphan existing volumes, including the in-container Claude Code login). See `docs/RENAMING.md`.
    - **The maintainer-only steps to finalize and release** (accounts, tokens, repo settings, tagging) are tracked in `docs/MAINTAINER_TODO.md`.

## Open-source governance

83. **Public-repo rules for everyone, not just this workstation.**
    - `CONTRIBUTING.md` (three rules: no secrets, no personal information, no real agent data or statistics derived from it), `MAINTAINERS.md` (identity, hooks with personal patterns per maintainer, reviewing sensitive paths such as workflows, the dev container, scripts, build files and dependencies, incident response, tokens, releases, security reports), `SECURITY.md` (private reporting through GitHub, scope and documented limits), a PR template with the safety checklist, and issue forms that warn against pasting transcripts or secrets. Blank issues are disabled, and security goes to the private channel.
    - A `public-safety` CI job runs `scripts/check-public-safety.sh --range` on every push and PR: content, new file names and commit messages, but not contributors' git identities, which are theirs to choose.
    - Hooks and CI invoke the script through `bash`. Its executable bit was recorded as 644 because the repo uses `core.filemode=false` (created on Windows); that's now fixed in the index.
    - **License:** the official Apache-2.0 text (byte-identical to apache.org's `LICENSE-2.0.txt`, verified by SHA-256), with "The glassbox authors" as copyright holder in `NOTICE`, a common form for multi-contributor projects that names no individual.

## M9: demo, purge, docs

84. **`glassbox demo` is fully isolated from real data.**
    - It writes five synthetic Claude Code sessions (plus one subagent) into `<temp>/glassbox-demo/claude/projects`, imports them through the normal adapter into `<temp>/glassbox-demo/data`, and serves that database. It ignores `GLASSBOX_DATA_DIR` and `GLASSBOX_CLAUDE_DIR` entirely.
    - The folder is recreated on every run. It's only deleted if it carries the `.glassbox-demo` marker file, so a pre-existing folder with that name is never wiped.
    - Timestamps are relative to "now", so the demo always looks recent. Secret-shaped values are built at runtime and are obviously fake. A test checks that the expected rules fire (8 rule ids), that the fake secret never reaches a preview, and that the subagent is linked.
85. **`glassbox purge` deletes an allowlist, never a directory tree.**
    - It removes only the files glassbox creates (`glassbox.db` and its `-wal`/`-shm`, the pre-rename `blackbox.db` equivalents, `checkpoint-signing.key`, `spool/`), then removes the data directory only if it's now empty. A user-written `rules.toml` is kept on purpose. So `GLASSBOX_DATA_DIR=$HOME purge` can't delete anything else.
    - It lists the paths and their size first and asks the user to type `purge`. Without a terminal it refuses unless `--yes` is given (exit code 2).
    - It doesn't touch the Claude Code hook in `settings.json`; it tells the user to run `setup claude-code --remove`. Editing another tool's settings during a deletion is surprising, and `setup` already does it carefully.
86. **Unimplemented-command plumbing removed.** Every command is now implemented, so the "not implemented yet (milestone N)" path and its exit code 2 are gone.

87. **Faster CI builds.** CI builds without debug info (`CARGO_PROFILE_DEV_DEBUG=0`), and the native-install check uses `cargo install --debug`, which reuses the test build instead of a full optimized rebuild. That rebuild was the slowest step, most of all on Windows. The check still proves that `cargo install` and the installed binary work on all three OSes; optimized builds are covered by the release workflow (cargo-dist).

88. **#87 reverted.** CI went red after the speed-up, so `ci.yml` is back to its last good state (`41be169`): debug info stays on and the install check builds in release mode again. Speed it up again only after reading the failing logs.
89. **Packaging with cargo-dist 0.34** (`dist-workspace.toml`, generated `.github/workflows/release.yml`, `.github/build-setup.yml`).
    - It builds macOS (x86_64 and arm64), Linux (x86_64 and arm64) and Windows (x86_64), plus shell and PowerShell installers, the npm package `glassbox-agent` and the Homebrew formula `glassbox` (tap `momo774/homebrew-tap`).
    - The build setup builds the web UI first, because it's embedded into the binary.
    - **It runs only when a maintainer pushes a version tag**; on pull requests it only runs `dist plan`. Publishing needs the `NPM_TOKEN` and `HOMEBREW_TAP_TOKEN` secrets.
    - Workspace `publish = false` stays (no accidental `cargo publish`); the CLI opts into dist with `[package.metadata.dist] dist = true`.
90. **Fuzzing:** `fuzz/` (cargo-fuzz, outside the workspace, never published) has four targets: transcript lines, hook payloads, search queries and the shell lexer. They're fed by `#[doc(hidden)]` entry points. `.github/workflows/fuzz.yml` is **manual only** (60 s per target), so it never slows CI.
91. **Performance check (synthetic data, debug build):** about 33 MB of transcripts (48k events).
    - Every UI query took under 25 ms (goal: under 100 ms).
    - The database was about 4× the transcript size.
    - Import was slow: about 0.1 MB/s with unoptimized crates. A release build is faster, but import speed needs work after v0.1 (profile the ingest writer and FTS updates).
    - The benchmark file was removed to keep the repo lean; it can be recreated from this description.

## V1, milestone V0: closing the v0.1 gaps

92. **Import speed: search rows are linked by `events.fts_rowid`** (migration 0004, `FTS_VERSION` 2).
    - Indexing an event used to `DELETE … WHERE event_id = ?`, but `event_id` is an UNINDEXED FTS5 column, so every insert scanned the whole index and imports were quadratic.
    - Now each event records its index rowid. Re-indexing deletes by rowid; a rebuild reuses the events' rowids and sets the links.
    - Existing databases rebuild the index once on open (`old_search_index_is_rebuilt_with_row_links`).
    - SQLite's page cache is raised to 64 MiB (default 2 MiB).
    - **Synthetic benchmark, release build:** 16 MB went from 78 s to under 4 s; 64 MB takes about 18 s (about 3.7 MB/s, roughly linear).
    - Remaining cost by elimination: search indexing about 50%, the ledger about 25%, risk rules about 12%. All of that is work the product needs; parallel parsing is the next lever if it's ever needed.

## V1, milestone A1: event model v2

93. **Trace ids, surfaces and context on every event; schema validation with quarantine** (migration 0005).
    - **Ids:** `trace_id`, `span_id` and `parent_span_id` are OpenTelemetry-compatible and derived deterministically: one trace per session, one span per event; the parent is the parent event, otherwise the turn's prompt. Determinism makes re-import, merge and backfill idempotent. Real OTLP ids are kept when a source provides them (A9).
    - **`surface`:** AgentTrace's operational, cognitive or contextual. Tool results are contextual because they carry outside content into the agent's context.
    - **`context`:** derived URLs, domains and SQL metadata (client, operations, tables, reported row count). It goes through redaction, and credentials are stripped from URLs.
    - **Validation without a schema-engine dependency:** the published JSON Schema (`crates/core/schemas/event.v2.json`) is mirrored by hand-written checks, and tests compare the schema's properties, required fields and enums with the Rust model. Invalid events go to `quarantine` with a reason; their raw record is still stored and chained.
    - **Backfill:** older databases are backfilled on open, from stored columns.
    - **Out-of-range timestamps** never move session bounds.
    - **New rule `data.large-sql-read`** (medium): database client output reporting 10,000 or more rows. It uses the existing `output` condition, so the rule engine needed no change.
    - **UI:** a surface filter in the replay ("Actions / Reasoning / Inputs"), plus trace details on tool cards. **Search:** `surface:` filter.
    - **Cost:** the enrichment and validation make import about 8% slower (synthetic 64 MB, release: 3.7 → 3.4 MB/s), still about 17× faster than v0.1. The backfill runs once per database (a `meta` marker).

## V1, milestone A2: control tags

94. **Rules carry `controls`, verified against the official sources** (2026-12-03, after the maintainer allowlisted the sources).
    - **Frameworks:** the SOC 2 criteria come from the AICPA *2017 Trust Services Criteria (revised points of focus, 2022)* PDF; the OWASP ids from the official per-risk pages of the *Top 10 for Agentic Applications 2026*. The catalog (`crates/core/rules/controls.toml`) lists only verified ids.
    - **Validation:** rules referencing a catalog framework with an unknown id fail to load, which catches typos. Other frameworks (e.g. ISO 27001) are allowed in user rules but not checked.
    - **ISO 27001 isn't built in:** its control list isn't freely available to verify against.
    - **Titles** are short descriptions in our own words; the AICPA text is copyrighted, and the docs link to it.
    - **Mappings reviewed against the official definitions:**
      - `edit.outside-project` moved from ASI03 to ASI02 (scope overreach is tool misuse; ASI03 is escalation through delegation and credentials).
      - `edit.agent-config` also gets ASI03 (permissions and hooks).
      - CC7.3 and CC7.4 aren't on rules: they describe incident evaluation and response, which glassbox supports as evidence.
    - **Storage:** a `controls` JSON column on `risk_tags` (migration 0006). The built-in rules changed, so every event is re-tagged on first open.
    - **Compatibility:** `owasp = "ASIxx"` in user rules still works and becomes `OWASP-ASI:ASIxx`. `owasp_id` stays in the API for compatibility.
    - **Wording:** "evidence relevant to", never "compliant" or "violation". A test scans the catalog and disclaimer for banned words, and the UI shows the disclaimer in the By-control view.

## V1, milestone A3: security overview home screen

95. **The home screen (`/`) is the security overview; the sessions list moved to `/sessions`.**
    - **Six tiles:** risky actions (high and critical), secret reads, prompt injection (labeled heuristic), new domains, new MCP servers, and log integrity. Each tile and finding links to the risk feed or the exact replay moment.
    - **Time window:** 7 days, 30 days (default) or all time.
    - **Data:** `GET /api/v1/overview` makes one read-only query set. New domains and MCP servers come from the existing first-seen table.
    - **Log integrity** is verified on demand by `GET /api/v1/verify` (the same checks as `glassbox verify`, read-only, so GET is fine under the existing GET-only guard), cached for 5 minutes in the UI. It isn't precomputed: the local server opens the database read-only.
    - **"Secret exposures"** (seen → sent) arrive with A6; until then the secrets tile counts secret reads.
    - **README** leads with security: a new opening, and a "How is this different?" section comparing session viewers and observability/eval tools.

## V1, milestone A4: causal chain

96. **Causal chains are computed on demand, not stored** (instead of the `chain_links` table sketched in the plan).
    - `glassbox_core::chain::build` derives the chain from one session's events in display order: parent ids, the turn (since the last main-agent prompt; for subagent work, the launch's turn), tool results read in that turn, injection-flagged results from earlier turns, the request each flagged result came from, and the last reasoning step.
    - Deriving it is cheap and can never go stale or disagree with the data, and it needs no migration. A6 adds secret sources to the same builder.
    - **Inputs are tool results only:** that's where outside content lives. A web fetch call shows up as the `source` of a flagged result instead of as a duplicate input.
    - **Caps:** at most 8 plain inputs (the most recent) and 5 earlier injection findings; injection-flagged inputs of the turn are always included.
    - **Honest wording:** the chain shows what the agent could have acted on; it can't prove causation. The API and UI say so on every chain.
    - **UI:** "Why did this happen? Trace it back" on every risky replay card opens `/chain/<event>`. Steps are labeled (Prompt, Source, Possible injection, Input read, Reasoning, Call/launch, This event), content is plain text, and each step links into the replay.
    - **Tested** end to end with a synthetic web fetch → injected text → `curl | sh` session.

## V1, milestone A5: prompt-injection detection

97. **A scored heuristic detector with confidence, measured on a synthetic corpus** (`crates/core/src/injection.rs`, `docs/detection.md`).
    - **Signals:** instruction overrides, encoded payloads (base64 or hex decoding to instructions), role markers, directives addressed to agents, instructions in hidden markup, and hidden or bidi characters. Weighted scores map to low, medium or high confidence.
    - **Discount:** text that discusses prompt injection is discounted unless it is also obfuscated.
    - **Agent instruction files** (`CLAUDE.md`, `AGENTS.md`, …) are skipped by path: instructions there are intended.
    - **Rules:** they gain `detector = "prompt_injection"`, and the built-in `injection.instructions-in-output` uses it. The finding's severity follows the confidence, capped by the rule's severity. Findings carry `confidence` (migration 0007).
    - **No new dependencies:** the base64 and hex decoding are a few lines.
    - **Measured:** 16/16 malicious samples at the expected confidence and 0/30 benign false positives. The test enforces every expected confidence, at most 5% false positives, and none at high confidence. The corpus is small and written by us, and the docs say so.

## V1, milestone A6: secret exposure tracking

98. **Secrets are tracked by keyed fingerprint, seen → sent, through the rule engine** (`docs/secrets.md`).
    - **Ingest:** before redaction, the redaction patterns (`redact::find`) scan what the agent saw (prompts, and the full tool output or the raw record, since previews are already redacted) and what it sent (network-capable shell commands, web fetches, MCP calls, file writes).
    - **Sightings:** `secret_sightings` (migration 0008) stores `HMAC-SHA256(per-install key, value)[..16]`, the kind, the event, the direction and the channel. The HMAC is hand-rolled over `sha2` and checked against RFC 4231; the key comes from `getrandom` and lives in `meta`. No new dependencies.
    - **Rules:** `secret-exposure.sent` (high; network, mcp) and `secret-exposure.written` (medium; file) use a new `secret_flow` condition. They live in TOML (users can disable them, they carry controls) and survive re-tagging, which rebuilds the flow from stored sightings. Any earlier sighting counts, across sessions.
    - **Chain:** the event where a sent secret was first seen becomes a `secret_source` step, even from another session.
    - **Overview:** a "Secrets sent out" tile and section.
    - **Demo:** reads `.env`, then calls an API with the key.
    - **Leak test:** previews, the search index, findings, sightings and API JSON never contain the value. The raw record blob keeps the transcript as before.

## V1, milestone A7: MCP and tool inventory

99. **Inventory from tool use plus source-reported metadata; changes become findings** (`docs/inventory.md`, migration 0009).
    - **Tool use** comes from every stored call, backfilled from existing events by the migration.
    - **Versions and descriptions** arrive as `Observation.tools` (`ToolInfo`) from sources that report them. Claude Code transcripts don't, so the OTLP receiver (A9) is the first such source.
    - **Change detection:** a description change (on normalized text) or a version change is logged in `inventory_changes` with before and after (redacted, truncated) and attached to the reporting event.
    - **Rules:** an `inventory_change` condition drives `supply-chain.tool-description-changed` (high) and `supply-chain.mcp-server-version-changed` (low). They re-tag from the stored changes, like secret flows. Findings reported for an earlier event re-evaluate that event.
    - **UI:** a Tools page (`/tools`) with servers, tools and before/after changes, as text only.

## V1, milestone A8: Codex CLI, Gemini CLI and Cursor

100. **Three new transcript adapters, same pipeline, read-only** (`docs/agents.md`).
     - **Codex CLI rollouts:** `call_id` links calls and results; prompts come from `user_message`, because model-history user messages carry injected context.
     - **Gemini CLI:** JSONL with in-place rewrites (same id → same dedupe key → merge), `$set` and `$rewindTo`, plus legacy JSON files re-read when they change (`jsonl::poll_whole_file`).
     - **Cursor CLI transcripts:** no ids or timestamps, so keys come from the line (plus the subagent) and times from the file mtime.
     - **Cursor IDE `state.vscdb`:** read with `rusqlite` (already a workspace dependency; now also used by ingest) through a read-only URI, falling back to `immutable`. It's never written; a test checks the bytes are unchanged.
     - **Shared helpers** in `adapters/common.rs`; one tool-name → kind mapping across agents. `Agent::GeminiCli` added.
     - **Risk rules without a project directory** (Gemini, Cursor IDE): home-relative and system paths now count as outside the project. Before, nothing did.
     - **CLI:** `glassbox`/`import` read every agent found; `import --path` stays Claude Code only. CLI tests point every agent location at empty folders: a new test showed that, without that, `import` would read the machine's real Claude Code data. The data only went into a deleted temporary directory, never into the repository.
     - **Fuzz targets** for each parser, plus a local hostile-input test.
     - **Deferred:** `setup` for the Codex, Gemini CLI and Cursor hooks (transcripts already give full replay), and Codex token usage.

## V1, milestone A9: OTLP receiver

101. **A local OTLP/HTTP receiver with a hand-written protobuf decoder, writing to a spool** (`docs/otel.md`).
     - **Receiver:** `glassbox up` listens on 127.0.0.1:4318 (`--otlp-port`, `--no-otlp`; a busy port is a warning, not an error) for traces and logs, as protobuf or JSON.
     - **Protobuf:** decoded by about 300 lines covering only the OTLP trace and log messages, into the OTLP/JSON shape, so everything after decoding handles one format. That's instead of `prost` and `opentelemetry-proto`: no new dependencies or build-time code generation, and the decoder is depth-limited and fuzzed (`otlp_request`).
     - **Spool:** the receiver only appends flattened records to `spool/otlp/`, and the normal import maps them to events. This reuses the durability, cursor and dedupe path, and keeps the HTTP handler trivial.
     - **Mapping:** GenAI and OpenInference spans become calls, results, replies, agent runs and prompts, with real trace and span ids. Claude Code logs merge with transcripts through prompt and tool-use ids. Tool descriptions and MCP versions feed the inventory. A new agent, `otel-sdk`, covers everything that isn't recognized by `service.name`.
     - **Browser protection:** requests with an `Origin` header are refused, as are non-OTLP content types, bodies over 8 MiB and compressed bodies.
     - **`setup claude-code --otel`** adds five `env` entries and refuses if any OpenTelemetry setting exists with another value, in the file or the environment. Removal deletes only glassbox's exact values.
     - **Deferred:** gRPC (port 4317) and gzip-compressed requests.

## V1, milestone A10: v0.2 hardening and release prep

102. **Version 0.2.0; Phase A complete; stop before Phase B.**
     - **0.1.0 was never published, so the first public release is 0.2.0.** The CHANGELOG draft groups the Phase A security features ahead of the v0.1 foundations. The maintainer tags and publishes; `docs/MAINTAINER_TODO.md` now says `v0.2.0`.
     - **Hardening:**
       - **Import speed:** re-measured after A5–A9 on the synthetic benchmark (release, 64 MB): 3.3 MB/s, against 3.4 after A1, so the new per-event analysis costs almost nothing.
       - **New untrusted-input parsers** (Codex, Gemini, Cursor, OTLP) all have fuzz targets and a local hostile-input test.
       - **CLI tests** never read the machine's real agent data.
       - **`doctor`** reports which other agents it found.
     - **Docs:** the README (status, supported agents, commands, roadmap), architecture, API, event schema, controls, detection, secrets, inventory, agents and OTel docs are all current.
     - **Stop:** at the maintainer's request, work stops after A10. Phase B needs the license decision, the plan's open decisions and an approved threat model first.

## Maintenance

103. **Windows: re-restricting the data directory no longer locks out its own files.** `restrict_dir` ran `icacls /inheritance:r /grant:r <user>:(OI)(CI)F /T`. On files the inheritance-flagged grant doesn't apply, but `/inheritance:r` still strips their inherited entry. So every spool file the hook wrote (they rely on inheritance) became unreadable on the next open, and hook data never imported on Windows. Found through CI logs (`hook_spools_silently_and_always_exits_zero`, failing since before V1).
     - **Fix:** restrict the directory itself, then `icacls <dir>\* /reset /T` so existing contents inherit the private entry, and strip broad groups from the directory only.
     - **Regression test:** a Windows-only test re-restricts a directory with files created before and after.

## V1, milestone B0: decisions before the team server

104. **The maintainer's Phase B decisions (2026-12-04), all as recommended in `docs/threat-model.md` and `docs/plan-v1.md`:**
     1. **License: Apache-2.0 for everything**, including the server, so there's one license and one binary (`docs/license-decision.md`). A DCO sign-off for outside contributions keeps future options open.
     2. **Raw records never sync.** The server receives redacted events and per-org re-keyed secret fingerprints only.
     3. **Visibility:** members see their own sessions and their projects' sessions; admins and owners see the whole org. Every view and export goes to the access log.
     4. **Storage:** Postgres for teams and SQLite for small single-node servers, both tested. The master key comes from an environment variable or key file (KMS later).
     5. **The threat model is accepted.** Phase B (B1 onward) may start.

## V1, milestone B1a: storage interfaces

105. **The API reads through `Backend` and `ReadStore` traits; SQLite implements them** (`docs/storage.md`).
     - **Server state** holds `Arc<dyn Backend>`, and every handler, the live-update stream and exports use `&dyn ReadStore`. The server crate no longer touches SQLite directly.
     - **The write side** is the existing `ObservationSink`.
     - **Scoping belongs to the backend** (callers pass no scope, and out-of-scope items come back as `None`), so organization isolation in B2 lives in one place, under test. `raw_record_blobs` moved behind the interface; the team server returns none.
     - **Staging:** Postgres (B1b, tested in CI, since the dev container has no Postgres or Docker) and S3-compatible blobs (B1c) follow.
     - **No behavior change locally:** the full suite passes unchanged, plus a test with a scoped backend.

106. **PostgreSQL in the dev container image, for local backend tests.** Postgres tests otherwise only ran in CI (a 15-minute round trip). Debian's `postgresql` package is installed at image build, before the firewall, so the allowlist doesn't change. No service runs: tests `initdb` and start a throwaway server in a temp directory as the non-root user and stop it afterwards. CI uses a Postgres service container, so product code and CI don't depend on the dev container. Takes effect after a container rebuild.

## V1, milestone B1b: Postgres backend

107. **A Postgres backend sharing every query with SQLite through a small `Db` interface.**
     - **Shared code:** `read.rs`, search, ledger verification, secret flows and blob reads now take `&dyn Db` (SQLite dialect, owned rows), so the row decoders and nearly all SQL are shared. `pg::translate` handles placeholders, `json_each`, `instr` and `LIKE`. A few queries were made portable (aggregation in Rust instead of `json_group_array`, explicit `CAST(? AS TEXT)`, a count-based change token, `CASE` sums).
     - **Tenancy:** one schema per organization, chosen over row-level security. Queries need no `org_id` predicate that could be forgotten, and isolation can be enforced by database roles per schema (B2). Deleting an org is `DROP SCHEMA … CASCADE` plus destroying its key. The threat model's intent (isolation enforced at the data layer, proven by tests) is unchanged.
     - **Schema** (`migrations-pg/0001_org.sql`): it mirrors SQLite with BIGINT, BYTEA and the `"C"` collation for identical ordering. Search uses `search_body` plus `pg_trgm` (the extension lives in `public`).
     - **Dependency:** `postgres` 0.19 (synchronous client, MIT/Apache; pulls `tokio-postgres`, whose `tokio` we already use).
     - **Connections:** one per request for now, without TLS to the database (on the same host or network). Pooling and database TLS come with the server (B2).
     - **`pg::copy_from`** copies a SQLite store into an org. It's used by the tests now, and B4's sync ingest builds on it.
     - **Parity test:** every `ReadStore` method returns identical JSON on both databases over synthetic data (Claude Code, Codex and Gemini fixtures, injection and secret-exposure sessions). Verification passes on Postgres, edits and deletions are detected there, re-copying is idempotent, and a second org sees nothing. It runs locally (throwaway server) and in a new CI job (Postgres 17 service, required).

## V1, milestone B1c: S3-compatible blob storage

108. **Blobs can live in any S3-compatible bucket (AWS S3, R2, MinIO), via a `BlobStore` trait.**
     - **Content-addressed and verified:** objects are keyed `<prefix>blobs/<hash[0..2]>/<hash>` and stored as one zstd frame. Writes are idempotent (`HEAD` first), and every read is re-hashed, so a bucket operator can delete a blob but can't swap one in silently. Hashes are validated before any request, which also keeps keys path-safe.
     - **Postgres reads fall back to the blob store** (`PostgresBackend::with_blobs`) for blobs not in the database. `blobs::copy_db_blobs` moves a database's blobs into a store; B4's sync uploads into it directly.
     - **Dependency:** `ureq` 3 with rustls (MIT/Apache; rustls and ring, plus webpki-roots, whose CA data is CDLA-Permissive-2.0, now allowed in `deny.toml`). It's synchronous like the store, and B3's login, B4's sync and B6's webhooks need an HTTPS client anyway. Rejected: `object_store` and `rust-s3` (async, and pull in reqwest/hyper stacks); hand-written TLS is out of the question.
     - **Signing:** AWS Signature V4 is written out (about 40 lines) on the existing `sha2`, with HMAC-SHA256 moved to `glassbox_core::ids::hmac_sha256` and shared with secret fingerprints. It's checked against AWS's two published S3 examples.
     - **Safer defaults:** path-style URLs (all three services accept them); plain `http://` only on loopback unless `allow_insecure_http` (e.g. MinIO on a private Docker network); no redirects; S3 error bodies are reduced to their `<Code>`; the secret never appears in `Debug` output.
     - **Tests:** an in-process mock S3 server verifies every request's signature and payload hash (round trip of a real store's blobs, idempotence, missing objects, a swapped object is rejected, wrong credentials). The Postgres parity test serves blobs from a blob store after deleting them from the database.
     - **Deferred to B2:** configuration (flags and environment), envelope encryption of objects with per-org keys.

## V1, milestone B2a: team server accounts, roles and visibility

109. **`glassbox server`: local accounts, organizations, roles and projects, with visibility enforced by Postgres** (`docs/team-server.md`).
     - **Visibility in the database, not the handlers:** each org gets a NOLOGIN role that can read only its schema. Team readers `SET ROLE` to it and set `glassbox.viewer`/`see_all`/`repos`, and row-level-security policies (`migrations-pg/0002_visibility.sql`) filter sessions and everything that hangs off them. The shared `read.rs` SQL and the API handlers stay unchanged, and a missing setting means seeing nothing. This complements #107: schemas separate organizations, and RLS separates users within one. Tested both ways: removing `SET ROLE` makes the visibility test fail.
     - **Control plane** in its own schema (`glassbox_control`): users (argon2id via the `argon2` crate; password hashing is never hand-rolled), orgs, memberships, projects (matched to sessions by `git_repo`), browser logins (only SHA-256 of the token stored, 12-hour expiry) and an append-only access log (a trigger refuses UPDATE, DELETE and TRUNCATE; entries outlive their org).
     - **The `Auth` trait** keeps SSO possible later without touching handlers.
     - **The server reuses the local API:** handlers read through a per-request `RequestBackend` (team mode) or the server's own backend (local mode). Team mode's server-wide backend is `NoAccess`, so a request without a scoped reader sees nothing.
     - **Request rules:** state-changing requests must be same-origin JSON (`Origin` must equal `--public-url`, and `Content-Type: application/json`). `SameSite=Strict` cookies, `Secure` with HTTPS. Five failed sign-ins per email per 15 minutes trigger `429`. Unknown emails cost a real argon2 verification, so timing doesn't reveal accounts.
     - **Operations:** the database URL comes only from `GLASSBOX_DATABASE_URL` (no flag, keeping passwords out of shell history and `ps`). New users' passwords are read from stdin (piped or typed; typed input is visible, so prefer piping from a file or a password manager). TLS is terminated by a reverse proxy.
     - **Simplifications to revisit:** the control plane uses one shared connection and readers open one per request (pooling later); the sign-in throttle is in memory, per process.
     - **Still in B2:** encryption at rest with per-org keys, and retention.

## Maintenance: CI minutes

110. **Pull requests run the Rust job on Ubuntu only; pushes to `main` run Ubuntu, macOS and Windows.** On a private repo, macOS minutes bill at 10x and Windows at 2x. Three full runs at once (a push plus two Dependabot PRs) used up the account's Actions allowance, after which GitHub stopped starting jobs (they fail in about a second with no runner). Dependabot PRs touch dependencies, not platform code, and `main` still gets the full matrix. Two related fixes: the public-safety scan allows GitHub's bot address in Dependabot's sign-off, and `dist` allows Dependabot's action bumps in the generated `release.yml` (`allow-dirty = ["ci"]`). Once the repo is public, Actions minutes are free and PRs can get the full matrix back.

111. **Correction to #110: pull requests run the full Rust matrix again.** The CI changes were reverted to the last known-good config, then only the fixes for real failures were re-applied: `dist` `allow-dirty = ["ci"]` (for Dependabot's `release.yml` bumps), the Postgres job running the team-server tests one at a time (CI shares one database; parallel runs failed intermittently), `--no-fail-fast`, and the safety check accepting GitHub's bot addresses. Limiting PRs to Ubuntu stays an option if Actions minutes run short again.

## V1, milestone B2b: encryption at rest

112. **Full content is encrypted with per-organization keys; redacted previews and search text are not.**
     - **Keys:** a master key file (`glassbox server init-key`, mode 600, refused if other users can read it) wraps a random AES-256-GCM key per org (`glassbox_control.org_keys`). The team server won't create orgs or serve content without it (`GLASSBOX_MASTER_KEY_FILE`).
     - **Encrypted:** blobs, in Postgres (codec `enc-<codec>`) and in S3 (`GBE1` header, per-org prefix). The associated data binds each ciphertext to its org, purpose and content hash, so ciphertext can't be moved between orgs or addresses. Shared read and verification code decrypts through `Db::unseal_blob`, so only connections holding the org's key can read content.
     - **Not encrypted:** redacted previews and `search_body`, so the server can search with `pg_trgm`. Encrypting them would mean decrypting and scanning every row per search. The threat model is amended to say so: a dump reveals metadata and redacted previews, not full content.
     - **Crypto-shredding:** deleting an org deletes its wrapped key before its data.
     - **Dependency:** `aes-gcm` (RustCrypto, MIT/Apache); authenticated encryption is never hand-written.
     - **Limit:** whoever holds both the master key and the database can read everything (stated in `docs/team-server.md`). KMS integration is later.

## V1, milestone B2c: retention

113. **Per-organization retention, applied hourly by the server.**
     - **Policy:** `orgs.retention_days` (control migration 0003; NULL keeps everything). A pass deletes sessions that ended before the cutoff and everything keyed to them, then unreferenced blobs, in one transaction.
     - **The ledger stays:** its records hold only hashes and ids, and the tamper-evident chain is the point. Deleted blobs go into `pruned_blobs`, and verification reports them as `blobs_pruned` instead of `MissingBlob`. Deletion by policy is recorded, never silent.
     - **The access log stays:** it is evidence (#109).
     - **Control-schema migrations** are now an ordered list applied under an advisory lock, so several server processes can start at once.
     - **Not yet:** deleting S3 objects. They remain encrypted, and org deletion shreds their key.

## V1, milestone B3 (part 1): device login, control plane

114. **Laptops log in with the OAuth 2.0 device authorization grant (RFC 8628).**
     - **Flow:** a laptop gets a secret device code and a short user code (`XXXX-XXXX`, 20 unambiguous letters). A signed-in member approves or denies the user code for an organization within 10 minutes. The laptop's next poll receives a device token exactly once (the poll that deletes the code issues it).
     - **Storage:** only SHA-256 hashes of device codes and tokens (`control_0004.sql`). Tokens are prefixed `gbxd_` so secret scanners can recognize them.
     - **Validity:** a token is valid only while it isn't revoked, its user isn't disabled, and the user is still a member of the org. Users list and revoke their own devices, and `revoke_device_token` serves `glassbox logout`.
     - **Next (part 2):** the HTTP endpoints, `glassbox login`/`logout` with the token in a private file, and the approval page in the UI.

## V1, milestone B3 (part 2): `glassbox login`

115. **`glassbox login <server>` / `logout`, the device endpoints and a standalone `/device` approval page.**
     - **Endpoints:** the laptop's (`device/code`, `device/token`, `device/logout`) need no `Origin`, because they carry no cookie for a cross-site request to ride on. A foreign `Origin` is still refused, and starting logins is rate-limited server-wide. Browser endpoints keep the same-origin JSON rule.
     - **Token storage:** `<data dir>/team.json`, created with mode 600 and restricted like the rest of the data dir (Windows: ACLs). An OS keychain was considered and deferred: it adds a dependency per platform, and the data dir already holds more sensitive data (full transcripts and the signing key) under the same protection.
     - **Device names** default to `glassbox on <os>`, not the hostname, so nothing about the machine leaks unless the user chooses `--name`.
     - **The server URL** must be HTTPS; HTTP only on localhost.
     - **The approval page** stands alone (no app shell or live updates), uses react-query, shows untrusted text as text, and tells users to approve only a code from their own terminal (the device-flow phishing caveat).
     - **Tests:** the real binary against a real server (login, approval, private file, refusing a second login, logout revocation), the HTTP flow in the team API test, and UI tests for the page.

## V1, milestone B4 (part 1): sync

116. **Laptops sync redacted data from a cursor over their own database; the server owns attribution.**
     - **No separate outbox:** the local SQLite store is the outbox. `sync.json` holds a cursor (`events.rowid`, `sessions.updated_at`, the inventory's newest time), advanced only after the server accepts a batch. Offline loses nothing, a crash resends at most one batch, and the disk cost is a few bytes. Uploads are idempotent upserts (sessions and events update as agents keep working; everything else keeps the first copy).
     - **Redaction on the laptop:**
       - previews are already redacted;
       - full outputs are redacted with the same rules and re-addressed by the hash of the redacted text, so the server can verify them;
       - binary outputs, and outputs over 4 MB, keep only their preview;
       - raw records and their columns are never sent, and the server refuses them anyway.
     - **Attribution:** the device token decides the user and org. Sessions are stamped with the user, a session already owned by someone else is never updated, and rows (events, findings, touches, usage, sightings) aimed at another user's sessions are refused and counted. A member could still claim a session id first if they knew it in advance; agent session ids are random UUIDs.
     - **Validation:** a fixed allowlist of tables and columns (so column names in SQL come only from the allowlist), at most 20,000 rows and 48 MB per batch, and blob hashes checked.
     - **Inventory changes** get a server-side id derived from their natural key, because local ids collide across devices.
     - **Next (part 2):** per-device ledger continuity, where the server verifies each laptop's hash chain and flags gaps.

## V1, milestone B4 (part 2): per-device chains

117. **The server verifies each device's ledger chain, at sync and at verify time.**
     - **What syncs:** ledger records (canonical JSON with hashes, ids and the record's origin; never content), into `device_ledger` keyed by `(device_id, seq)`. The device id comes from the token.
     - **At sync:**
       - each record must hash to its `hash`;
       - it must link to the device's previous record (or to GENESIS at seq 1);
       - a record the server already has must not change.
       Violations go to `device_chain_problems` (`bad_hash`, `gap`, `break`, `rewritten`); the first copy is kept and nothing is silently fixed.
     - **At verify:** `PgStore::verify` reports the first recorded problem, then rechecks every stored record and link, which catches edits made in the server's database later (`altered`, `gap`, `break`). It falls back to the ordinary ledger check when no device has synced.
     - **Visibility:** owners and admins see every device chain; members see their own (row-level security on `user_id`).
     - **Limits:**
       - signed checkpoints aren't verified server-side yet (each device's public key would need registering at login);
       - a device can still withhold its newest records (the server only knows what it received), as the threat model states.

## V1, milestone B7: Docker image and compose

118. **A distroless, non-root image; a compose stack with Postgres; CI runs the whole team flow against it and scans it.**
     - **Image:** a multi-stage build (web UI with pnpm, then the binary with the UI embedded) onto `gcr.io/distroless/cc-debian12:nonroot`. That means no shell or package manager, a non-root user, and only the binary. Rustls with built-in roots means no CA bundle or OpenSSL.
     - **Compose:** Postgres 17 (C locale, health check) and glassbox. The container is read-only with a tmpfs `/tmp`, drops every capability, sets `no-new-privileges`, and is published on 127.0.0.1 only. Secrets come from `.env` (ignored by git; `.env.example` documents them).
     - **Configuration from the environment:** `GLASSBOX_LISTEN`, `GLASSBOX_PUBLIC_URL`, and `GLASSBOX_MASTER_KEY` (64 hex). The key file remains the preferred option outside containers; mounted files rarely have the right owner and mode in containers. Uses clap's `env` feature, no new crate.
     - **CI (`docker` job):** `scripts/compose-e2e.sh` builds and starts the stack, creates an admin and two members, and connects two laptops with the image's own binary through `glassbox login`, approving via the `/device` endpoints. It then syncs a different synthetic agent from each and checks that members see only their own sessions, the admin sees both, the device chains verify, and the access log recorded the views. Trivy then fails the build on fixable high or critical vulnerabilities. Dependabot keeps the base images current.
     - **Not included:** MinIO. Synced full outputs go to Postgres (encrypted), and wiring S3 into `server run` is a later option (`docs/storage.md`).

## V1, milestone B5 (part 1): team UI

119. **One app, two modes, detected from one request.** The local app is only reachable after its sign-in link sets a cookie, and it has no `/api/v1/me` (404). A team server answers `/api/v1/me` with 200 or 401.
     - **The gate:** it shows the local UI, the team sign-in page, or an organization picker, then the same shell with the existing pages, which the server already scopes per user.
     - **Team-only additions:** an org switcher, the signed-in email and sign-out in the header; *Computers* (list and revoke devices); *Access log* for owners and admins (also enforced by the server).
     - **Shared code:** the sign-in form is shared with `/device`.
     - **Next (part 2):** filtering by developer and project. Session summaries don't carry their owner yet, and user names live in the control plane, not the org schema.

## V1, milestone B6: alerts and exports

120. **Per-org destinations (Slack, signed webhook, OTLP logs) fed by the findings a sync stores for the first time.**
     - **What's new:** `sync::ingest` reports which findings it inserted (Postgres `RETURNING (xmax = 0)`), so resends never re-alert.
     - **Delivery:** in a background thread after the sync transaction commits, with three attempts. Sync never waits on a destination.
     - **Alert rule:** severity ≥ the destination's minimum (default high), plus every secret exposure and every high-confidence injection (the plan's two must-alert cases). OTLP exports send every finding.
     - **Payloads:** no tool output or secret values. Slack text escapes `& < >` (Slack's own rule), so untrusted text can't mention `@channel`, ping users or forge links. Lengths are capped. Webhooks are HMAC-SHA256 signed over `timestamp.body` (Stripe-style), with the secret shown once.
     - **OTLP:** JSON logs with `traceId`/`spanId` from the event model, which joins findings to the agent's own traces; the plan's "trace/span ids and control tags".
     - **SSRF:** https only; hosts resolving to loopback, private, link-local, CGNAT or other special addresses are refused; no redirects. An explicit server flag allows private targets. The check runs when a destination is added and before each delivery; DNS can still change between the check and the request, a stated limit.
     - **Secrets at rest:** URLs and webhook secrets are encrypted with the org key (`control_0005.sql`) and never logged.
     - **Dependency:** `ureq` in the server crate (already in the workspace).

121. **B5 part 2: developer and project filters.** Session summaries now include `user_id` and `git_repo`, omitted from the JSON when empty, so the local API is unchanged. A team-only `GET /api/v1/team/directory` returns the selected org's members (names and roles) and projects, for any member of that org. The sessions page shows each session's owner and filters by developer and team project. Filtering is client-side over the already-scoped list, so it can never widen what someone sees.

122. **The image moves to Debian 13 (trixie) bases** (`node:24-trixie-slim`, `rust:1-slim-trixie`, `gcr.io/distroless/cc-debian13:nonroot`). The image scan (#118) failed the Debian 12 runtime on a fixable high-severity OpenSSL CVE. glassbox doesn't use OpenSSL (it uses rustls), but the library ships in the base image, and the scan rightly blocks fixable high or critical issues, so it stays as strict as it is.

## V1, milestone B8: definition of done

123. **V1's definition of done is verified item by item in `docs/v1-dod.md`, with the test behind each claim.**
     - **Added:** an explicit offline-then-online test (`crates/cli/tests/login.rs`): a sync against an unreachable server fails without losing anything, and the next one delivers everything.
     - **Deviations, stated rather than hidden:**
       - no MinIO in compose (#118);
       - the five-second clarity check needs a person;
       - alerts and S3 are verified against exact-payload mocks and AWS's published signing examples, not live services.
     - **Local secret claim, scoped precisely:** on the laptop, raw records and full outputs stay as recorded, by design; everything indexed, shown, exported or synced is redacted.

## Phase C: enforcement, approvals and SIEM (proposed 2026-12-06; adopted 2026-12-07, see #137)

These record the design in `docs/plan-phase-c.md`, built on the research in `docs/research/phase-c.md`. Nothing is implemented yet. Questions only the maintainer can settle (D1–D16) are listed at the end of the plan; each entry below that depends on one says so.

124. **Phase C order and scope.** Proposed order C1 → C4 → C2 → C3 → C6 → C7 → C5 → C9 → C8 (the maintainer proposed C1 → C4 → C3 → C2 → C5 → C7 → C6 → C9 → C8).
     - C2 before C3, because an approval's "why" is built from C2's session context.
     - C6 earlier, because the simulator is what makes switching a rule to `block` safe; `policy test` moves into C1.
     - C7 before C5, because the SOC matters more to the positioning than another agent; install for the four existing agents moves into C1.
     - Pending D14.
125. **Policy is evaluated inside `glassbox hook`, with no daemon.**
     - The raw payload is spooled before anything is evaluated, so a crash still leaves the record.
     - A fast path exits when no rule above `observe` and no self-protection check can apply.
     - The hook never calls the network (except a configured team approval), never delivers to a SIEM, and never writes the database.
     - It has an internal budget of 2 s (excluding approval waits), far below every agent's hook timeout, because most agents fail open on a timeout.
     - Alternative rejected: a resident decision service. It would be faster after warm-up, but the hook would depend on something that may not be running, and Rust start-up is cheap (target p99 under 30 ms).
126. **Decisions `observe | warn | guide | ask | block`; strictest wins; default `observe` for every built-in rule.**
     - Rules gain `decision`, `message`, `guidance` and `phase`. A `[decisions]` table in `rules.toml` switches built-in rules without restating them.
     - A post-execution rule can't be `ask` or `block`: it's refused at load, because it would promise prevention that can't happen.
     - Every built-in rule gets a written message and guidance.
127. **Layers: the strictest decision any layer sets wins, and loosening only happens through explicit, expiring, recorded exemptions.**
     - The layers are built-in, org floor, managed, project and user.
     - This is the simplest rule that guarantees users and projects can't loosen the org floor, and it lets a repository's own policy file (which an agent can edit) only tighten.
     - Alternative rejected: "most specific wins", which needs a separate floor mechanism and lets a project file relax the user's choices.
128. **Provenance as named conditions, not an expression language.**
     - The conditions are `after_injection`, `untrusted_input`, `secret_flow` (pre-execution adds `@file`, redirections and resolvable `$VAR` references), `secret_destination`, `first_contact` and `canary`, all ANDed.
     - Every condition is a documented, tested function that the simulator can explain, and there is no parser to probe.
     - OR is written as two rules. CEL is the candidate if users need more. Gryph uses CEL and another tool a custom `when:` language.
     - Pending D5.
129. **Session context is a fold of the session spool, cached in a MAC-protected state file.**
     - The spool is append-only, written only by the hook, and already holds post-tool outputs, so there is nothing new to trust.
     - A missing or invalid state is rebuilt from the spool, so deleting it gains nothing.
     - A spool that shrank or changed is an integrity event. Context conditions then evaluate to *unknown*, which `ask` and `block` rules treat as matched and `observe`, `warn` and `guide` don't.
     - Post-tool hooks become synchronous when a context rule is enabled (pending D6).
     - Same-user processes outside the hook path can still rewrite both files, and the docs say so.
130. **Self-protection is compiled in (`core::guard`), evaluated first, can't be disabled or exempted, stays on during `pause`, and fails closed.**
     - **Settings files:** structured edits to agent settings are simulated, and allowed only if glassbox's entries survive and no global switch-off appears. Shell writes to those files are blocked.
     - **Data directory:** it is pinned in the hook command (`--data-dir`), so a project's agent `env` can't redirect the hook.
     - **Hard cases:** commands past the analysis budget (8 levels, 4096 commands, 50 ms), or with an encoding we can't decode, count as touching protected paths only if their text mentions something protected.
     - **Enforcement gaps:** a tool call in a transcript that has no pre-execution receipt while hooks are installed becomes an enforcement-gap finding.
     - Pending D1 (blocking from install) and D12 (agents can't run `glassbox up`, `server`, `approve`, `pause`, and similar commands).
131. **Approvals use the agent's native prompt only where it really prompts, and an out-of-band queue everywhere else.**
     - **Native:** Claude Code and Copilot CLI, plus Cursor for shell and MCP only. Not when the payload shows an auto-approve mode.
     - **Out of band:** Codex has no ask. Gemini's undocumented `ask` can downgrade a Gemini policy deny into a prompt, so it isn't used.
     - **Waiting:** an inline wait, then a deny that keeps the request pending. A late approval becomes a grant scoped to `once`, `session` or `window`, bound to an action key, never a whole rule.
     - **The agent can't answer its own approval:**
       - answers carry a MAC from a protected key;
       - `glassbox approve` needs a TTY and a code that is shown only out of band, and refuses to run under an agent process;
       - the UI needs its sign-in cookie;
       - self-protection guards the key and the commands;
       - the remaining limit is an agent that drives the desktop or browser, and the docs say so.
     - Pending D8 (timings).
132. **Receipts are spool lines chained by the ledger.**
     - `ask`, `block` and approval answers are also signed individually with Ed25519, so an evidence bundle can prove them without the database.
     - A checkpoint is forced after every `block` or approval receipt.
     - Each receipt points at a stored policy snapshot of exactly what was enforced.
133. **The hook identifies its real caller.** Devin CLI, Cursor and Copilot CLI run hooks from Claude Code's settings files, so a "Claude Code" hook can receive their payloads.
     - The caller is identified from agent-specific environment variables and payload fields.
     - If that agent has its own glassbox hook, the imported one exits at once.
     - Otherwise the call is recorded under the right agent, and enforced only if that agent's protocol is supported.
134. **SIEM export runs from a durable outbox over the store, never from the hook.**
     - **Delivery:** at least once, using the event id as the idempotency key. Batching is by bytes for each destination, with classified retries, configuration errors that pause the sink, and a bounded backlog that records what it drops.
     - **Payload:** one canonical security event (`schemas/security-event.v1.json`) feeds every encoder. Every finding and decision carries trace and span ids, the rule and its controls, the "why", and a deep link.
     - **What never leaves:** secret values. Fingerprints are omitted by default or re-keyed per destination.
     - **Where it runs:** the team server sends for teams.
     - **Formats:**
       - ASIM Agent, Alert and Audit Event for Sentinel;
       - ECS for Elastic;
       - CIM-style fields for Splunk;
       - `CEF:0` and RFC 5424 over TLS for syslog;
       - OCSF 1.10 by default, with 1.8 selectable (pending D13);
       - Standard Webhooks headers added to webhooks.
     - Another tool's generic sinks run synchronously in the hook with no retry, and Gryph has stdout only.
135. **The detection content pack has Sigma (spec v2.1) as its source of truth: our own rules, Apache-2.0.**
     - Nothing is copied from SigmaHQ (DRL 1.1) or Elastic (Elastic License v2).
     - Splunk, Sentinel and Elastic content is generated with pinned pySigma backends in a CI-only job.
     - Every rule is tested with `sigma match` on synthetic positive and negative events.
     - Pending D9.
136. **Agents and evidence.**
     - **Agents:** add GitHub Copilot CLI in C5. Defer OpenCode (a TypeScript plugin with no hook timeout) and Devin CLI (no native ask, undocumented history). Windsurf is not feasible: it is now Devin Desktop and its hook format was removed. Pending D3.
     - **Evidence:** bundles are verified by a standalone `glassbox-verify` binary and an offline HTML page.
     - **AARM:** `docs/aarm.md` is a partial self-assessment that never claims "AARM-compliant" or "AARM-conformant". Those claims need the AARM working group's review, production customers and a certification.
137. **The Phase C plan is adopted with every recommendation (2026-12-07).** The maintainer asked to finish the plan without changing any recommendation. So D1–D16 in `docs/plan-phase-c.md` take their recommended answers, and the "pending" notes in #124–#136 are resolved as follows:
     - **D14, order:** C1 → C4 → C2 → C3 → C6 → C7 → C5 → C9 → C8 (#124).
     - **D1:** self-protection blocks from install. It is the one exception to observe by default (#130).
     - **D2, fail modes:**
       - `observe`, `warn` and `guide` fail open;
       - `ask` and `block` fail closed only when such a rule could apply;
       - self-protection always fails closed;
       - the agents' own fail-closed switches are set on pre-execution hooks once any rule is at `block`.
     - **D3, agents:**
       - add GitHub Copilot CLI in C5;
       - defer OpenCode and Devin CLI;
       - Windsurf is not feasible;
       - the `grok` CLI and Antigravity CLI come later, after a research pass (#136).
     - **D4, SIEMs:**
       - delivery is first-class for all nine destinations;
       - detection content is first-class for Splunk, Sentinel and Elastic, and community-maintained (through Sigma) for the rest;
       - Amazon Security Lake is not in Phase C.
     - **D5:** named conditions, with CEL only if users need more (#128).
     - **D6:** post-tool hooks become synchronous when a context rule is enabled (#129).
     - **D7:** team approvals are free, like the rest of the team server.
     - **D8, approval timings:**
       - a 60 s inline wait;
       - pending requests kept for 15 min;
       - grants default to `once`;
       - window grants last at most 24 h (#131).
     - **D9, content-pack tooling:**
       - pySigma and sigma-cli, pinned, in a CI-only job and a dev script, never as a product dependency;
       - an Elasticsearch service container in CI;
       - no Splunk container (#135).
     - **D10:** Windows has the same 30 ms target, and the measured number is published either way.
     - **D11:** the UI doesn't change policy. It shows the simulation, the snippet and the command.
     - **D12:** agents can't run `glassbox up`, `server`, `approve`, `pause` and similar commands; `demo` stays allowed (#130).
     - **D13:** OCSF 1.10 by default, with 1.8 selectable (#134).
     - **D15:** the IANA private enterprise number and ASIM vendor registration are optional maintainer actions.
     - **D16:** team approvals post a Slack link to the Approvals page; interactive buttons come later.
     - A later entry can still change any of these, as long as it comes before the milestone that depends on it starts.

## Phase C, milestone C1a: the decision engine

138. **C1a builds policy decisions into `glassbox hook` for Claude Code, as designed in #125–#126 and #132, with these implementation choices:**
     - **Where the code lives:**
       - `core::policy` (decisions, phases, fail modes, receipts, combining matches);
       - the rule engine (`decision`, `message`, `guidance` and `phase` per rule, `[decisions]` and `[fail]` in `rules.toml`);
       - a new crate `glassbox-hooks` (policy loading with last-known-good, pause, the Claude Code protocol, receipts).

       The hook parses payloads with the importer's own parser, so the hook and the importer always see the same event.
     - **Receipts only when they say something:** a receipt is written when the decision is above `observe`, or a fail mode applied. An action no rule could stop takes the fast path and leaves only its payload, as before Phase C. With the default policy, nothing changes.
     - **Phases are inferred:** a rule that needs a tool's output (`output` patterns, a detector, or only `tool_result` kinds) is `post`. `ask` or `block` on a `post` or `prompt` rule is refused when the policy loads, and `combine` also downgrades them to `guide` after the fact.
     - **Session-history conditions** (`first_seen`, `secret_flow`, inventory changes) never match inside the hook until C2 provides session context. They still flag at import.
     - **`PreToolUse` is now synchronous** in `setup claude-code` (it was asynchronous, which can't enforce). The other hooks stay asynchronous; `setup` upgrades old installs.
     - **`ask` when Claude Code won't prompt** (`bypassPermissions`, `dontAsk`) denies with an explanation, rather than silently allowing, until out-of-band approval arrives in C3.
     - **Fail modes:** the decision runs in a thread with a 2 s budget; a panic or timeout applies `[fail]` for the strictest rule the kind and tool prefilter says could apply. A panic *outside* the decision (reading stdin, loading policy) ends silently with exit 0, i.e. open, so a glassbox bug never breaks the agent.
     - **The pause file** is MAC'd with `keys/state.key` (created on first pause, owner-only), and its length is capped at 24 h when written and re-checked when read.
     - **Receipt signatures:** `ask` and `block` receipts are signed with the existing checkpoint key when it exists; the hook never creates keys. A checkpoint is forced after each enforced block.
     - **Not changed yet:** the spool file name stays `<session>.jsonl`; the agent prefix comes with C1b's caller identification.

## Phase C, milestone C1b: Codex CLI, Cursor, Gemini CLI

139. **The same decisions through Codex CLI, Cursor and Gemini CLI hooks, `glassbox install` for all four agents, and caller identification. The formats come from the docs, with verification by field names.**
     - **Protocols** (`crates/hooks/src/agents.rs`, next to `claude.rs`; the runtime in `run_for` is agent-neutral):
       - **Block:** exit 2 with a non-empty reason on stderr. All three honor it, and an empty reason fails open in Codex and Gemini, so glassbox always writes one. Cursor also gets `permission: deny` with `user_message` and `agent_message`.
       - **Ask:** Cursor's native ask is used on `beforeShellExecution` and `beforeMCPExecution` only. Everywhere else (Codex, Gemini, Cursor's other tools), `ask` denies with an explanation until out-of-band approval arrives (C3), because their native ask is unsupported, ignored, or can downgrade their own denies.
       - **Guide:** context before the tool where accepted (Claude Code, Codex), otherwise with the result (Cursor `additional_context`, Gemini `AfterTool`).
       - **Always answering Cursor:** every Cursor permission hook gets valid JSON (`permission: allow` when nothing applies), because missing or invalid output can block there.
       - **No double decisions:** Cursor's `preToolUse` skips shell, MCP and reads, since their dedicated hooks decide them once.
       - **Codex argv commands** (`["bash","-lc","…"]`) are normalized to the script, and `apply_patch` targets come from the patch text (the importer's own `patch_paths`).
     - **Spooling:**
       - Non-Claude payload lines are tagged `"agent"` in `spool/<agent>-<session>.jsonl`. The importer skips tagged payload lines, because those sessions come from the agents' own transcripts, but chains their receipts.
       - Claude Code's spool name is unchanged, so existing cursors stay valid.
       - The receipts' `event_id` link stays Claude-only for now.
     - **Caller identification (#133):**
       - A hook installed for Claude Code that receives a Cursor payload (`cursor_version` or `conversation_id`) uses Cursor's protocol.
       - With `DEVIN_PROJECT_DIR` set, the call is recorded as Devin and never enforced.
       - An unknown `--agent` value is recorded, never enforced, so a typo can't block anything.
       - Copilot CLI identification comes with its adapter (C5).
     - **`glassbox install`:**
       - It edits `~/.codex/hooks.json`, `~/.cursor/hooks.json` and `~/.gemini/settings.json`, honoring `CODEX_HOME`, `CURSOR_CONFIG_DIR` and `GEMINI_CLI_HOME`. Claude Code goes through the existing `setup` logic.
       - It applies the same rules as `setup`, and by default installs for every agent whose config directory exists.
       - **Fail-closed switches (D2):** pre-tool hooks get `onFailure: block` (Codex) or `failClosed: true` (Cursor) only when the policy has an `ask` or `block` rule at install time. Gemini has no such switch, and Claude Code's isn't set yet. Re-running `install` after changing the policy keeps them in step (`policy set` comes later).
       - The Gemini hook is named `glassbox`, so `doctor` can check whether it was disabled by name (C4).
     - **Verifying the formats without sharing data:** the formats follow the docs checked 2026-12-06. `glassbox hook-fields` prints only event and field names, never values, from the payloads received, so the maintainer can confirm the formats against real agents safely. Raw spool lines can hold personal data (Cursor sends `user_email`) and are never shared.

## Phase C, milestone C1c: hook latency

140. **The hook stays fast by compiling and checking only what can decide, with latency measured by spawning the real binary on three OSes.**
     - **Measured as an agent sees it:** `crates/cli/examples/bench_hook.rs` (no new dependency) spawns the release `glassbox hook` with realistic payloads, in six scenarios from the default policy to every built-in rule at `block`, and reports p50, p95, p99 and max.
       - On Linux the p99 is 4.8 ms on the fast path and at most about 11 ms with every rule blocking. Targets: under 10 ms and under 30 ms.
       - CI's `bench` job runs it on Linux, macOS and Windows on every push to `main` (not PRs, to save release builds), publishes the table in the run summary, and fails above a 60 ms p99. A regression gate against the previous run (+25%) needs stored baselines and is left for later.
     - **Lazy patterns:** a rule's regexes compile on first use (`OnceLock`), because the hook is a short-lived process per tool call and most rules never apply to a given event.
       - Rules from the user's `rules.toml` are still compiled at load, so a bad pattern is reported then.
       - The built-in rules are tested to compile.
       - A pattern that fails to compile lazily makes its rule never match, rather than match more than written.
     - **Decision first:** the fast-path prefilter (`strictest_for`) skips observe-only rules before touching any pattern. The hook evaluates only rules above `observe` (`evaluate_enforcing`), since observe-only matches are flagged at import as before, so receipts list the rules that decided. `policy test` still shows every matching rule.
     - **Where time went before:** the prefilter compiled every pattern of every rule matching the event kind (about 25 for a shell command), even when nothing could decide.
     - **Timing in tests:** the debug-build golden test no longer asserts a wall-clock bound. On Windows CI runners a single in-process call exceeded 2 s, so latency belongs to the release benchmark, which will show whether Windows itself is slow. Separately, the hook no longer re-applies the spool folder's permissions on every call (#139's fix, which spawned `icacls` on Windows).

## Phase C, milestone C4a: self-protection

141. **Self-protection is a compiled-in guard (`core::guard`) checked before every rule on every pre-tool call, for every enforcing agent. It is on with any policy, enforced during a pause, and fails closed** (as designed in #130; `docs/self-protection.md`).
     - **Protected:**
       - **Data directory:** nothing in it may be read or changed, except policy files, which stay readable; the same goes for any ancestor of it (for deletes and moves).
       - **Agent settings files:** user level per agent, honoring their config-dir variables, plus the same files in the current project.
       - **The running binary,** and **`<project>/.glassbox`**.
       - **glassbox's state-changing commands:** an explicit allow-list of read-only subcommands; everything else is blocked.
       - **`kill`-family commands** naming glassbox.
     - **Edit simulation:**
       - A structured edit of a settings file (Write with full content, Edit/`old_string`, MultiEdit) is applied to the file as it is on disk. It is allowed only if every glassbox hook entry survives byte-for-byte and no switch-off appears (`disableAllHooks`, Gemini `hooksConfig`, Codex `[features] hooks = false`, `GLASSBOX_*` in `env`).
       - An edit glassbox can't simulate is refused.
       - Shell writes to these files are always refused.
     - **Seeing through commands:** the existing lexer plus unwrapping:
       - `sh -c` and friends, `eval`/`exec`, `su -c`, `find -exec`/`-delete`;
       - base64 piped to a shell;
       - PowerShell `-Command`, `-EncodedCommand` (UTF-16LE), `iex`, `Invoke-Command`, `Start-Process`;
       - `cmd /c`, lexed with Windows rules.

       Limits are 8 levels and 4,096 commands. Past them, or when undecodable, a command is blocked only if its raw text mentions glassbox, the data directory's name or a settings file name (Gryph's "assume the worst", narrowed).
     - **Lexer fix:** `${VAR}` and `${env:VAR}` no longer split commands at their braces. This affected every rule, not just the guard.
     - **Paths:** `normalize` expands home-directory and environment-variable forms, resolves relative paths against the action's `cwd`, handles the Windows prefixes and `:stream`/trailing-dot forms and the macOS `/private` aliases, and compares in lowercase. `expand` keeps case, for opening the real file in edit simulation.
     - **`--data-dir` pinned by `install`:** a project's agent settings can't redirect the hook to another policy via `GLASSBOX_DATA_DIR`. `is_glassbox_hook` is now shared with the guard (any arguments after `hook`).
     - **Rendering fix:** an enforced decision wins over the "paused, would have been" message (found by the test).
     - **Not yet (C4b):**
       - `doctor` hook integrity and `--fix`, the settings watcher in `up`, and enforcement-gap findings from transcripts;
       - resolving symlinks in operands' existing prefix (only the data directory itself is canonicalized);
       - interpreter one-liners (`python -c`).

## Phase C, milestone C4b: hook integrity, the settings watcher, enforcement gaps

142. **The detection side of self-protection: `doctor` hook integrity with `--fix`, a settings watcher in `up`, and enforcement-gap findings from transcripts.** These cover what the guard (#141) can't stop: same-user processes outside the hook path (tier B). The full list is `docs/bypass-catalog.md`.
     - **Integrity means "`install` would change nothing", plus no switch-off.**
       - `doctor` applies `install`'s own pure `apply` to a copy of each agent's config. Events with no glassbox hook are **missing** (fail); entries that differ from what `install` writes now are **stale** (warn: another binary, an older install, or fail-closed now due).
       - Switch-offs are found with the guard's `switch_off` (now public, plus a TOML form for Codex's `config.toml`) in the user's settings and the current project's.
       - `doctor --fix` reruns `install` for missing or stale agents only. It **never removes a switch-off**: that's the user's own setting, so doctor reports the file and the key.
     - **`install`/`setup` record what they installed.**
       - `<data dir>/hooks-installed.json` holds, per agent, whether its hooks were intact when last checked. It lives in the protected data directory.
       - The first install records a `hook_installed` integrity event; `--remove` records `hook_uninstalled`. These open and close the interval in which gaps count, and they're chained in the ledger.
       - `setup claude-code` now pins `--data-dir` too, like `install`. Only the default settings file is recorded (a `--settings` test file isn't watched).
     - **The watcher** runs in `up`'s existing poll loop, at most every 5 s, only for agents `install` recorded.
       - It checks presence and switch-offs, not staleness: an outdated entry still runs.
       - On a change it records `hook_removed` or `hook_restored`, once per transition, and prints a line.
       - The planned high-severity finding for a removed hook waits for an integrity view in the UI and SIEM (C7a). The event is in the ledger and `integrity_events` now.
     - **Enforcement gaps, Claude Code only.**
       - The importer records each `PreToolUse` the hook spooled in `hooked_calls` (migration 0011).
       - After each import pass (and every 30 s in `up`), transcript tool calls are judged if they meet all of these: inside an install interval, not failed (an error result means it never ran), older than a 60 s grace period, and not in `hooked_calls`.
       - Such a call is an `integrity.enforcement_gap` finding (high) when the session has other hooked calls. It's one `integrity.unhooked_session` finding (medium, on the first such call) when the hook saw nothing from the session, which is typically a session started before the install.
       - A rowid watermark judges each event once. Calls still in their grace period hold it back. A rules retag (which clears findings) resets it.
       - **Other agents later:** their hook payloads aren't yet confirmed to carry the transcript's call ids (the maintainer's `hook-fields` step), so judging them now would produce false gaps.
     - **Deferred:**
       - Claude Code's `ConfigChange` hook (refusing a reload that drops glassbox), until its payload is checked against the real agent;
       - Gemini folder-trust checks in `doctor`;
       - the full several-hundred-case self-protection corpus. The guard's table tests plus the catalog's per-row tests cover every listed technique.
     - **Found while waiting for CI: the hook's spool append spun until its deadline on Windows,** about 2 s per hook call.
       - Cause: an append-only handle lacks the access `LockFileEx` needs.
       - Fix: open with read access too, and retry only on `WouldBlock` (separate commit, with a regression test).
       - This, not `icacls`, was the real cause of the earlier Windows timing failure (#140).

## Phase C, milestone C2: provenance

143. **Provenance rules: a session context folded from the hook spool, named conditions in `[rule.context]`, pre-execution secret references, and expected destinations per secret kind** (as designed in #126 and D5/D6; `docs/provenance.md`).
     - **One fold, two callers.** `core::context::SessionContext::fold` is the only place history becomes context. It tracks the turn, injection findings (the existing detector, on outputs capped at 1 MiB), untrusted inputs, secret fingerprints and contacts.
       - The hook folds spool payloads.
       - The importer folds stored events, from previews. Secrets come from the store's sightings there, because previews are redacted.
       - Rules see a `ContextView` built by `ContextView::build`, the same for both.
     - **Conditions:** `after_injection`, `untrusted_input`, `secret_destination` (`unexpected`/`unverified`) and `first_contact` (`session`/`ever`), as in the plan. `canary` waits for C9.
       - `secret_flow` now works before the action: the hook computes the secrets the action sends (including references) and matches them against the session's fingerprints and the store's sightings.
       - `first_seen` stays import-only, because it records sightings as it matches. `first_contact` is the pre-execution equivalent.
     - **The hook's state:** `state/<spool name>.context.json`, MAC'd with the existing state key. It covers the spool up to a length, with SHA-256 of the first and last 4 KiB at that length.
       - **Missing or forged state:** rebuilt from the spool.
       - **Shrunk or changed spool:** a `session_context_reset` integrity event, and `reset` is set permanently for that session, so the context is unknown from then on.
       - **Unknown context:** rules that ask or block treat their context conditions as matched, and every secret the action sends counts as seen; other rules don't match (D2).
       - Hashing only the edges (not the whole prefix) keeps each call proportional to what was added. A rewrite that keeps the length, the first 4 KiB and the last 4 KiB is not detected. That rewrite needs write access to the protected data directory.
     - **Fingerprint keys.**
       - Within a session, the hook fingerprints secrets under a key derived from its private state key, so it works from the first call, before any import has created the store's key.
       - "Seen in an earlier session" fingerprints the value under the store's key and looks it up read-only (`store::facts::HookFacts`).
       - Values are passed only in memory and never written.
     - **Cost control:**
       - The hook builds context only when an enforcing rule has context conditions (`RuleSet::needs_context`) and the fast path didn't apply.
       - The importer builds it only when a context rule matches on its other conditions (`RuleSet::wants_context`, a probe view that satisfies every condition).
       - The hook's fold reads only new spool bytes. Linux p99 is about 13 ms for a session with 500 tool results.
     - **Synchronous prompt and result hooks (D6):** `install`/`setup` make Claude Code's `UserPromptSubmit`, `PostToolUse` and `PostToolUseFailure` synchronous only when a provenance rule enforces (`setup::apply_with`). `doctor` reports an install that doesn't match as stale.
     - **Expected destinations:** `rules/secret-destinations.toml` (Stripe, GitHub, Anthropic, OpenAI, Slack, Google, AWS). A user's `[secret_destinations]` in `rules.toml` extends the lists. It's part of the rules fingerprint, so a change retags.
     - **The hero rule** `exfil.secret-after-injection` (critical; ASI01 and ASI02) observes by default, per D1; the C6 developer-safe preset will block it. `glassbox demo` has a sixth session showing it.
     - **References resolved before the action:** `@file`, `-T`/`--upload-file`, `< file`, `$VAR`/`${VAR}`/`%VAR%`/`$env:VAR`, in network commands only. Files are read up to 1 MiB, relative to the action's working directory. Variables come from the hook's environment, which is the agent's.
     - **Not in C2:** context from transcripts for agents whose post hooks carry no output (none of the four supported needs it, pending `hook-fields` confirmation); `policy test` with a session (the simulator, C6, replays history).

## Phase C, milestone C3a: informed approvals, part 1

144. **Approvals through glassbox when the agent can't prompt: MAC-signed requests and answers in the data directory, an inline wait while `glassbox up` runs, grants, `glassbox approve` at a terminal, and a signed receipt for every step** (as designed in the plan's "Approvals (C3)"; `docs/approvals.md`). C3 is split: **C3b** adds the UI Approvals page (the first state-changing local endpoint), desktop notifications, native-prompt outcome inference and `ask_via`.
     - **Channels.**
       - Native first, as before: Claude Code unless the session never prompts; Cursor for shell and MCP. An earlier glassbox grant answers before any native prompt.
       - Otherwise glassbox asks, but only while `glassbox up` runs. Its heartbeat file (`state/up.json`, refreshed every 5 s, fresh for 30 s) is the signal. Without it, the action is denied at once with how to approve next time, rather than making the agent wait for nobody.
     - **Answers need the code.** `glassbox approve` requires an interactive terminal and refuses under a known agent ancestor (Linux `/proc`, macOS `ps`; Windows not yet).
       - It asks for the request's 6-digit code, which only `up` prints (and, in C3b, the UI and the notification).
       - A request created while nobody was shown it can't be answered, which is why asking requires `up`.
     - **Files.**
       - `approvals/<id>.request.json` and `<id>.answer.json`, each MAC'd with `keys/approval.key`, and `<id>.used` for a consumed `once`.
       - Key creation is now atomic for every private key (written under a temporary name, then hard-linked into place), since the hook and the CLI can race.
     - **Grants are answers.** Rather than a separate grant store, an approved answer covers retries according to its scope: an unused `once` for the same action and session, `session`, or `window` until its end. A late approval is just an answer to the still-open request. A denial stops retries of the same action in that session until the request expires.
     - **The action key** is the SHA-256 of kind, tool and target: the whitespace-collapsed command, the path, the URL, or the canonical input. It never carries a secret in clear.
     - **Why** is the strictest matched rule's title and explanation, without its evidence. For provenance rules it carries the context detail (C2). It never includes agent-written text beyond the redacted, separately shown action.
     - **Rendering.** An approval renders as a `warn` with "Approved by … through glassbox"; a denial or time-out renders as a block, with the agent message from the plan.
     - **Receipts.** `Receipt::Approval` (signed with the checkpoint key) has the steps `requested`, `answered`, `used`, `timed_out` and `refused`. They're stored in a new `approvals` table (migration 0012), and a checkpoint is forced after an answer.
     - **Hook options.** `install`/`setup` now derive `HookOptions` from the policy: fail-closed (D2), synchronous context hooks (D6), and a pre-tool timeout of the inline wait plus 30 s once any rule asks. `doctor` compares against the same options.
     - **`[approvals]` in `rules.toml`:** `inline_wait_secs` (60), `request_ttl_secs` (900), `max_window_hours` (24), `max_pending_per_session` (3), per D8.

## Phase C, milestone C3b: informed approvals, part 2

145. **The Approvals page, desktop notifications, inferred native answers, and `ask_via`.** C3 is complete (`docs/approvals.md`).
     - **The first state-changing local endpoint,** `POST /api/v1/approvals/{id}`. The guard still rejects every other non-GET.
       - This one passes only with the sign-in cookie, the `Host` check, a **present** same-origin `Origin` (the read API tolerates its absence; this doesn't), and the per-launch CSRF token in `X-Glassbox-Csrf`. A custom header also forces a CORS preflight that the server never answers.
       - Answers report `navigator.webdriver` and are refused when it's set (a speed bump, stated as such).
       - The server records when each request was first shown, so a too-fast answer is marked suspicious.
       - The team server has no data directory, so its approval routes are `404`. Team approvals are C8.
     - **Live updates need nothing new.** Each request writes a receipt to the spool, which `up` imports, which changes the store's change token, so the existing SSE stream fires. The page also polls every 3 s.
     - **Notifications** use the OS's own tool: `osascript` with `on run argv`, `notify-send --`, or a PowerShell toast reading environment variables and XML-escaping them. Text is always data, never script. They're best effort and fire-and-forget.
     - **Native answers are inferred.** When the agent prompts itself, the hook records `requested` (channel `native`) and keeps a marker keyed by session and call id. The call's next post event records `answered`: approved if it ran, denied on `PostToolUseFailure`. The answerer is "the user at the agent's prompt (inferred)". A refused call that never produces a post event stays `requested`.
     - **`ask_via`** (`native` default, `glassbox`, `team` = glassbox until C8) is on rule definitions and on `[decisions]` table entries. When several asking rules match, any non-native preference wins.

## Phase C, milestone C6: simulator and presets

146. **Presets are a `preset = "<name>"` line in `rules.toml` under the user's own `[decisions]`. The simulator replays stored events through `RuleSet::evaluate_phase` with the importer's inputs and context fold, and the UI shows a simulation but never writes policy.**
     - **Presets live in `rules/presets.toml`** (built in, part of the rules fingerprint). Selecting one adds a `preset` layer between built-in and user. The user's `[decisions]` entries win, so tightening one rule doesn't mean copying a preset.
       - `developer-safe` blocks `exfil.secret-after-injection` (the hero rule), per the plan.
       - `strict` asks before first contact. That rule uses `first_seen`, which doesn't match in the hook (C2: `first_contact` is the pre-execution form), so in `strict` it acts at import and in the simulator. A later preset revision can switch to a `first_contact` rule.
       - Every preset states what it doesn't stop, and a test checks that each loads and names only real rules.
     - **`policy preset` and `policy set` edit text, not TOML trees,** so comments and layout survive (`core::policy_text`). The result must load before it's written, and the old file is kept as a dated backup. Self-protection already blocked every `policy` subcommand but `test` and `simulate`.
     - **The simulator** (`store::simulate`) replays events in global time order.
       - Each event is checked in its hook phase: calls pre, results post, prompts prompt. Its inputs are the stored previews or full inputs, the store's secret flows, inventory changes, and the C2 context view.
       - `first_seen` starts empty and fills as the replay goes.
       - It counts per rule (decision, layer, actions, sessions, projects, up to 20 examples) and per strictest decision.
       - **Parity** is a test, not a hope: the same synthetic session, decided live by `run_for` and replayed after import, yields identical pre-tool decisions (`crates/hooks/tests/parity.rs`).
       - The done-when test replays the demo with every rule at its strictest allowed decision and requires every import-time finding to appear.
     - **UI:** `GET /api/v1/simulate?rule&decision&days` (local only) drives a "what if" panel on each rule's Risks page. It shows the snippet and `glassbox policy set …` and never writes (D11).

## Phase C, milestone C7a: SIEM framework

147. **SIEM export reads the store, never the hook: a dispatcher in `glassbox up` (and `glassbox sinks flush`) delivers canonical security events to configured sinks, at least once, with per-type cursors in `sinks/<id>.state.json`** (as designed in the plan's "SIEM integration (C7)"; `docs/siem.md`).
     - **One canonical event, then pure encoders.** `core::siem` holds `SecurityEvent` (schema `crates/core/schemas/security-event.v1.json`, tested against the struct) and the encoders: OCSF 1.10 and 1.8, OTLP logs, the webhook body and the Standard Webhooks signature. The signature is checked against the spec's own example. Encoders are pure functions, so every format is tested offline.
     - **Rows become events in `store::siem`.** Findings come from `risk_tags`, decisions from `decisions`, and approvals and integrity events from their tables; actions are opt-in. The table's rowid is the cursor. The finding id is a hash of event and rule, so a rules retag (which reinserts tags) re-sends with the same id: at least once, with dedup on `id`.
     - **Failure classes:**
       - 2xx: accepted.
       - 401, 403, 404, or missing credentials: **pause** until the sink's configuration hash changes, reported by `doctor`.
       - 400, 413, 422: **split** the batch down to the single bad event and quarantine it to a local file.
       - Anything else, and network errors: back off exponentially (5 s × 2ⁿ, at most 10 min) with jitter, honoring `Retry-After`.
     - **Backlog bound:** per event type, 100,000 events or 7 days by default. The overflow is skipped and recorded as an `integrity.sink_backlog_dropped` receipt, so the drop is itself chained in the ledger and exported.
     - **C7a destinations:** `ocsf_file` (append, rotated at 50 MB), `ocsf_http`, `s3`, `otlp` and `webhook` (one request per event, so a failure part way stops at the last accepted event).
       - **The S3 archive is zstd (`.ndjson.zst`), not gzip:** zstd is already a dependency, and adding gzip only for this wasn't worth it. Tools that need gzip can transcode.
       - **No dependencies were added to the build.** The CLI now names `serde`, `toml` and `zstd` directly; all were already workspace dependencies.
     - **Fingerprints are never exported** (the plan's `omit` default). The `rekey` option is unneeded until an event type carries one.
     - **Team-server sending moves to C8a,** which syncs decisions, approvals and integrity events to the server. Until then, a laptop sends its own.
     - **Off the hook path, tested:** the hook never reads `sinks.toml`. A test runs the hook with a dead sink configured and checks the decision time and that no sink state was touched.

## Phase C, milestone C7b: SIEM destinations

148. **Splunk HEC, Elastic, Datadog, Microsoft Sentinel and syslog/CEF as sink kinds, each with a pure encoder in `core::siem` and a mock-receiver test; TLS syslog through `rustls` directly** (`docs/siem.md`).
     - **Idempotency per destination:**
       - **Elastic:** `create` with `_id` set to the event id; a 409 counts as delivered. Per-item results drive quarantine (4xx) and retry (429, 5xx).
       - **Splunk and Datadog:** the event id is in the event, to deduplicate on.
       - **Sentinel:** the id is `EventOriginalUid`.
     - **Sentinel uses ASIM-shaped records in a custom `Glassbox_CL` table,** through a `kind: Direct` DCR. The template is `content/sentinel/glassbox-dcr.json`, and a test checks its columns equal what `asim()` writes.
       - Writing into the built-in ASIM tables (`ASimAuditEventLogs` and the others) needs per-table DCR transformations and their exact column sets. That's the plan's "fallback `Glassbox_CL` with parsers", taken as the first step; the ASIM tables and the parsers come with the content pack and a real workspace run.
       - Tokens are cached per sink until a minute before they expire. A 401 refreshes once before the sink is considered misconfigured, and an Entra 400 is a configuration error.
     - **syslog:**
       - RFC 5424 with `origin` and `meta`, the message as JSON or `CEF:0`. The CEF and SD-PARAM escaping are tested.
       - TLS by default with octet counting; `tcp://` and `udp://` only when the URL says so. `HOSTNAME` defaults to `-`, so a machine name is sent only if configured.
       - TLS uses `rustls` and `webpki-roots` as direct dependencies, both already in the build through `ureq`, with the same `ring` provider. `ca_file` trusts a private CA instead of the public bundle.
       - A TLS mock test would need a certificate fixture; the framing and CEF are tested over TCP, and TLS is in the real-service manual runs.
     - **Datadog's 18-hour limit:** older events are sent with the arrival time and `original_time`, rather than routed elsewhere. S3 is there for archives.
     - **Not yet:** the IANA enterprise number for a `glassbox@<PEN>` structured-data element (D15, a maintainer step), and Splunk's `TA-glassbox` add-on (C7c, with the content pack).

## Phase C, milestone C7c: detection content pack

149. **The Sigma rules are checked in CI by a small Rust evaluator over their fixtures. Conversion to Splunk, Sentinel and Elastic with pySigma is a workflow run by hand, not part of CI** (adjusts D9).
     - **Why not pySigma in CI:** D9 wanted `sigma check`/`sigma match` in a CI-only job, pinned with hashes. This dev container can't reach PyPI (firewall, as designed), so hashes can't be generated or the job tried here. A CI job that can't be run locally would either fail or have to be soft. And without a `match` step it wouldn't test positives and negatives, which is the done-when.
     - **The evaluator** (`crates/core/tests/sigma.rs`) implements exactly the Sigma features the rules use: dotted fields that descend into arrays, equality and `startswith`/`endswith`/`contains` (case-insensitive), lists as OR, `and`/`or`/`not` conditions, and the `event_count` and `temporal_ordered` correlations.
       - It parses a YAML subset (block maps, block lists, scalars), so no YAML dependency is added. The rules are written in that subset.
       - It also checks every fixture deserializes as a canonical `SecurityEvent`, and that every rule has the required metadata, the Apache-2.0 license, a unique id and both fixture files.
     - **Rule ids** share the fixed synthetic prefix `a11a5e00-0000-4000-8000-`. The public-safety scanner flags UUIDs (real session ids) and now allows exactly that prefix.
     - **Conversion:** `.github/workflows/content.yml` (`workflow_dispatch`, read-only permissions) installs `sigma-cli` and the backends from `content/sigma/requirements.txt`, then runs `sigma check` and the conversions with our pipelines into an artifact, which is reviewed before it's committed. Pinning exact versions with hashes is a maintainer step, since it needs PyPI.
     - **Dashboards:** a Splunk Simple XML dashboard and Sentinel hunting KQL for now. A Sentinel workbook and a Kibana dashboard need a real workspace to export from; they come with the manual SIEM runs. Splunk's `TA-glassbox` add-on is the generated `savedsearches.conf` plus the dashboard, packaged when a maintainer has a Splunk instance to test it.

## Phase C, milestone C5: install and coverage

150. **Copilot CLI is the fifth agent, through its Claude-style PascalCase hooks and replayed from the hook spool. `uninstall --restore-backup` keeps a copy of what install wrote. Coverage is data with a generated doc. `discover` is local and read-only** (D3; `docs/enforcement-coverage.md`).
     - **Copilot CLI:**
       - `install` writes glassbox's own file, `~/.copilot/hooks/glassbox.json` (`COPILOT_HOME` honored). It uses the PascalCase events, which take Claude-style payloads. Handlers set `bash`, plus `powershell` with `&` so a quoted path runs, and `timeoutSec`.
       - The hook identifies it by `--agent copilot-cli` and uses the Claude Code protocol, native ask included.
       - Its spool lines are tagged `copilot-cli` and imported as Copilot CLI sessions (a new `Agent::CopilotCli`). Its own `events.jsonl` has no published schema; the hook payloads carry everything replay and findings need.
       - Self-protection and integrity treat its file (and `~/.copilot/config.json`, which can hold `disableAllHooks`) like other agent settings, and recognize `bash` handlers.
       - **Open:** Copilot also runs hooks from a repository's `.claude/settings*.json`. Those calls arrive as Claude Code with no field yet known to tell them apart. Confirming the payloads (and MCP coverage) is the maintainer's `hook-fields` capture.
     - **`uninstall`:**
       - Without flags, it equals `install --remove`.
       - `--restore-backup` restores the backup taken at the **first** install only if the file is byte-for-byte what glassbox last wrote. Otherwise it refuses and prints the lines that changed.
       - What was written is kept in `<data dir>/installs/<agent>.json`, in the protected data directory. If install created the file, restoring deletes it.
     - **Coverage as data** (`glassbox_hooks::coverage::COVERAGE`): `glassbox coverage` prints it, and `docs/enforcement-coverage.md` holds the generated table between markers. Tests fail if the doc differs or an enforcing agent lacks an entry. The UI view of it waits for C8's fleet view.
     - **`discover`** lists known agents found by binaries on `PATH`, config directories and VS Code extensions. It also lists running processes, MCP servers configured (Claude, Cursor, Gemini, Copilot JSON; Codex TOML; a project's `.mcp.json`) against those seen in use, and hook state (via `integrity::state_of`).
       - It flags agents without hooks, broken or switched-off hooks, agents glassbox can't hook, and MCP servers never seen in use.
       - It's read-only and offline. Collecting reports on the team server is C8.
     - **Test isolation fix:** the CLI test helpers now point `COPILOT_HOME` at a throwaway directory, as they do for the other agents. Before that, a test run wrote a hooks file into the developer's real `~/.copilot` (found and removed).

## Phase C, milestone C9: evidence, canaries, AARM

151. **Evidence bundles are one signed JSON file proving a contiguous run of ledger records up to a signed checkpoint. They're checked by a three-dependency verifier crate and an offline page sharing one spec. Canaries are generated rules from a protected registry. The AARM self-assessment is a tested table** (`docs/evidence-format.md`, `docs/aarm.md`).
     - **Contiguity over selection.** A session's records are interleaved with others', so a bundle carries every record from the scope's first to the first checkpoint at or after its last. That's what makes deletion and truncation detectable. Other sessions appear only as hashes, origins and ids.
       - Export forces a checkpoint at the head first.
       - Receipts are the raw spool lines (from the blob store), proven by their hash matching a record's `raw`. Signed receipts are verified over their JCS without `sig` and `v`, exactly how they were signed.
     - **The verifier crate (`crates/verify`)** depends only on `sha2`, `ed25519-dalek` and `serde_json`. It includes core's `jcs.rs` by path, so there's one canonicalizer, not two.
       - Tests export through the real hook, store and ledger, then check tampering re-signed with the device key: edit, delete, receipt rewrite, truncation. The chain and checkpoints still catch each.
       - `verify.html` reimplements the steps in plain JS with WebCrypto, pinned by a CSP script hash that a test keeps current. A vitest test runs its script against the committed synthetic fixture the Rust verifier also checks.
       - **Packaging `glassbox-verify` in releases** (cargo-dist `dist = true` and a regenerated release workflow) is left to the maintainer, because release configuration is theirs.
     - **Policy snapshots are fingerprints only.** Older policy texts aren't kept; keeping every policy version is a later change if auditors ask for it.
     - **Canaries:**
       - `canaries.json` (protected) holds path, kind and a distinctive token per canary. `core::canary::rules_toml` turns it into `canary.read` (path patterns, including `~/` and `$HOME/` forms) and `canary.sent` (token patterns over what an action sends).
       - The rules are appended in memory wherever a policy loads (store, hook, `policy set`/`simulate`, the server's "what if"), never written to the agent-readable `rules.toml`.
       - Content is generated at run time from OS randomness, says it's a canary, and is never committed. `add` refuses to overwrite; `remove` deletes only an unchanged canary.
     - **AARM:** every requirement row from the research's statement list, with a status and the named tests. A test fails on a missing row, an unknown status, a "met" without a test, or a cited test that doesn't exist. The page never claims conformance. Mostly partial is the honest outcome for an architecture-D tool without DEFER, MODIFY or intent embeddings.
     - **Claude Code fails closed:** `install` now sets `onFailure: "block"` on Claude Code's `PreToolUse` once a rule asks or blocks (2.1.295+). That closes the R1.3 gap the coverage table had marked.

## Phase C, milestone C8a: signed team policy

152. **An organization's policy is a signed `rules.toml` floor, layered in the hook. Exemptions travel inside the signed document. The server anchors each device's signed checkpoints** (`docs/team-policy.md`).
     - **One signed document per version** (`core::org_policy::OrgPolicy`): the policy text, exemptions, `allow_pause`, version and time. It is signed with Ed25519 over its JCS form.
       - The per-org seed is stored sealed with the org's data key (`org_policy_keys`, control migration 0006), so the master key protects it like content.
       - Versions only go up. A laptop never replaces a newer cached version with an older one, so a server (or a network attacker with a stolen copy) can't roll a computer back.
     - **Pinning at login, trust on first use.** `glassbox login` fetches the key over the same TLS connection as the device token and prints its fingerprint to compare out of band. The cached policy must also name the organization the computer logged in to.
     - **Layering (`RuleSet::load_layers`):**
       - org `[decisions]` and the org preset are a floor (the stricter decision wins);
       - org-defined rules replace local ones;
       - rules the org decides on or defines can't be disabled;
       - an org `[fail]` section is a per-decision floor, applied only when the org writes one (it is complete: omitted fields take the secure defaults);
       - `allow_pause = false` makes `pause` refuse and ignores an existing pause.
     - **Exemptions are part of the signed document**, not a separate channel. They lower one rule to `observe` (still detected and recorded) for a project subtree or everywhere, until a time on the laptop's clock. The matched rule's layer names the exemption.
       - The server limits them to 90 days and checks the rule exists. Granting publishes a new version; expired ones are dropped at the next version.
     - **`policy test` shares the hook's loader** (a `quiet` flag that writes and reports nothing). Before, it read only `rules.toml` and could show "observe" where the hook would block.
     - **Logout removes the cached policy.** A computer's owner can always leave the organization. Keeping policy on computers an organization administers is managed install (C8b).
     - **Receipts sync as the laptop's views** (allowlisted columns of `decisions`, `approvals`, `integrity_events`) into one `team_receipts` table, keyed per device. The raw signed receipts stay in the local ledger: the evidence bundle (C9) is how a third party checks them. A team UI for them is C8b's server pages.
     - **Anchoring:**
       - the device's checkpoint key is pinned on first sight (`device_keys`);
       - checkpoints are sent only once the records they cover are sent, verified with the pinned key and compared with the stored record (`device_checkpoints`);
       - a rewrite at or below a verified head adds a `truncated` problem to the existing `rewritten`;
       - new problem kinds: `key_changed`, `bad_checkpoint`, `checkpoint_mismatch`, `truncated`.
     - **Org schema upgrades:** new org tables are created with `IF NOT EXISTS` DDL (`migrations-pg/0003_anchoring.sql`), applied when an org is created and once per process to existing orgs on first connection. This avoids a version-numbered org migration runner for additive tables.
     - **Not in C8a:** a team UI for policy, exemptions and receipts (CLI only for now), team approvals, and managed install (all C8b).

## Phase C, milestone C8b (part 1): team approvals

153. **Team approvals reuse the local request files. `glassbox up` is the only process that talks to the server. The organization's policy key signs answers. Owners and admins other than the requester answer** (`docs/approvals.md` → Team approvals).
     - **No network in the hook.** The plan had the hook call the server with the device token. Instead the hook writes a MAC'd request marked `via = "team"` and waits as it already does. `glassbox up`, which holds the device token and already syncs, forwards it every 2 s and brings back the answer.
       - This keeps the token out of every hook process and out of the hook's latency budget.
       - It needs `up` running, which local approvals already require.
     - **The trust boundary is the server's signature, checked in the hook.** A team request's answer counts only if `TeamAnswer.verify_for` passes: the key pinned at login, and the same request id, action key and session.
       - The answer's verdict, scope and window must equal the signed ones.
       - `glassbox approve` and the local page refuse team requests. A locally MAC'd answer file without the signature is ignored.
       - The signed bytes are domain-separated (`"context": "glassbox-team-approval-v1"`) from policy documents.
     - **One org key, not two.** The policy key (C8a) also signs answers. A second "approval answer key" would need its own pinning and rotation for no gain: whoever can sign policy can already turn the ask off.
     - **Who answers:** owners and admins, never the requester. A per-rule approver role ("required approver roles" in the plan) is left for later; it needs a policy-schema field and UI.
     - **Bounds on the server:** at most 1 hour open, 20 open requests per device, 24-hour windows, and size limits on the forwarded text. Answers are written once (a conditional `UPDATE`) and logged in the access log.
     - **Slack gets a message with a link**, escaped like alerts. Answering in Slack (interactive buttons) stays a later option (D16).
     - **Compose e2e:** CI's Docker job now runs the round trip: policy push, alice's hook waits, her `up` forwards, a member is refused the list, the admin approves, and the hook exits 0.
     - **Fix found by the e2e:** `sync` returned early on a computer with no database and never fetched the policy.

## Phase C, milestone C8b (part 2): managed install

154. **A managed install is a set of files in system locations plus `managed.toml`, read from a fixed directory. It pins the key and organization over `team.json` and carries a signed policy copy. `doctor --managed` checks root ownership on Unix and leaves Windows ACLs to the deployment script** (`docs/managed-install.md`).
     - **The managed directory comes only from the command line.** It is fixed per OS (`/etc/glassbox`, `/Library/Application Support/glassbox`, `%ProgramData%\glassbox`), overridable only by the hidden `--managed-dir` flag that `install --managed --system-root` writes into hook commands (for tests and staging).
       - An environment variable was rejected: agents can set environment variables for hooks through project settings, and the managed layer exists to resist exactly that.
     - **The pin wins.** With `managed.toml`, the policy key and organization come from it, so a user editing `team.json` can't substitute a key. `login` is refused for another server, or for a server whose key differs from the pin.
     - **Two copies of the policy:** the user's (sync updates it) and the managed one (the MDM updates it). The newest version that verifies wins, so deleting the user's copy or logging out doesn't lift the floor.
     - **`allow_pause` is the AND** of the org policy's and `managed.toml`'s.
     - **Agent files:** Claude Code gets a `managed-settings.d/glassbox.json` drop-in rather than an edit of `managed-settings.json`, which may hold an organization's other settings. Codex, Cursor, Gemini CLI and Copilot CLI get their system or enterprise hook files, merged like `install` does.
       - Codex's `requirements.toml` is not edited: it holds other requirements, and a partial TOML merge risks breaking them. The docs and the install output say what to add.
       - The paths follow each agent's documentation; verifying them on real machines is on the maintainer's list.
     - **Hook commands carry no `--data-dir`:** one system install serves every user, each with their own data directory. They call a copy of the binary in a root-owned location (`/usr/local/bin/glassbox`, `%ProgramFiles%\glassbox\glassbox.exe`).
     - **`doctor --managed` on Unix:** every file and every ancestor directory must be owned by root and not group- or world-writable (sticky directories allowed). On Windows, a correct ACL check needs the Windows security API (a new dependency). So it prints a note, and the sample Intune script sets ACLs with `icacls`.
     - **`toml` in the store crate** reuses the workspace dependency core already has (`managed.toml`), so no new crate.
     - **The done-when's "managed install verified on each OS in CI where possible"** is met by `crates/cli/tests/managed.rs`, staged under a temporary system root on all three OSes. A privileged run against real system paths is left to the maintainer's VM check.

## Phase C, milestone C10: definition-of-done check

155. **Phase C is feature-complete. `docs/phase-c-dod.md` maps every definition-of-done item and every milestone done-when to its test. Where a check against a real product is still the maintainer's, it says so instead of claiming it.**
     - **Gaps found while mapping, fixed in this milestone:**
       - the S3 archive sink had no mock-receiver test of its own (only the shared S3 client did): `s3_archive_puts_signed_compressed_ocsf_objects`;
       - five destination tests didn't assert that blocked actions arrive (Splunk, Datadog, Elastic, Sentinel, syslog/CEF, plus the OTLP and OCSF file paths). They do now.
     - **The coverage table's "Managed install" row** now describes what `install --managed` does per agent, instead of "(C8)".
     - **Still open, listed in the done check and in `MAINTAINER_TODO.md`:** real-agent format captures, one run per real SIEM, the generated per-SIEM queries, managed paths on real machines, and release packaging. Nothing is published.

## UI redesign (2026-12-08)

Numbered #153 to #158 on the `ui-redesign` branch; renumbered #156 to #161 at the merge, because Phase C's #153 to #155 landed first.

The goal is the five-second check in `docs/v1-dod.md`: plain language first, technical detail one click away. The work is frontend only, with no API changes and no new dependencies. Only generic dashboard patterns are used; no other product's branding, colors, layouts or wording.

156. **A left sidebar grouped by purpose replaces the top bar.**
     - **Top level:** Overview and Findings, the two pages that answer "is anything wrong?".
     - **Investigate:** Sessions, Search and Files.
     - **Inventory:** Tools & MCP servers.
     - **Team** (team mode only): Computers, and Access log for owners and admins.
     - Findings is a top-level item, not a one-item "Findings" group.
     - **Narrow screens:** below the `lg` breakpoint the sidebar is an icon rail. Labels stay as accessible names and tooltips, and the team menu opens from an account button.
     - **One source for navigation:** it is defined once in `lib/nav.tsx`, and the command palette lists the same pages.
     - **The risk feed moved from `/risks` to `/findings`.** `/risks?…` redirects with its query string, so old links and bookmarks keep working. The server already serves `index.html` for unknown extension-less paths, so no server change was needed.
     - **Shared building blocks** (`components/ui/`): `PageHeader`/`PageBody`, `Card`/`Section`, `Table`/`Th`/`SortTh`/`Td`, `Switch`, and `InfoTip`. `InfoTip` is a hand-rolled tooltip (focus, hover, Esc), and its text comes only from `lib/glossary.ts`, never from transcript content.
     - **Tokens:** a small type scale (`text-page`, `text-section`, `text-meta`), softer borders, and sidebar surface tokens. The accent and risk colors are unchanged.
157. **The overview answers "is anything wrong, and where?" and nothing else.**
     - **Status line:** one plain sentence built from `by_severity`: "3 high-severity findings (1 critical) in the last 30 days", or "No high-risk activity in the last 30 days". It says "in the last N days" rather than "need review", because glassbox has no reviewed state for a finding to leave.
     - **Severity counts:** a single row for Critical, High, Medium and Low; `info` is left out. Each links to `/findings?severity=…&days=…`.
     - **Top findings:** the five most severe recent findings, merged from the overview's `risky`, `secret_exposures`, `injection` and `secrets` groups, deduplicated by event and rule, and sorted by severity then time. Each is one sentence (rule title, agent, project, relative time) with a Review link to the exact replay moment.
     - **Agent names:** the API's findings carry no agent, so the UI looks it up from the cached sessions list. Until that loads, the sentence leaves the agent out.
     - **Log integrity** is a small badge. Its accessible name is still `Log integrity: …`, and a tampered log still shows the problem in the badge text.
     - **New domains and MCP servers** fold into a closed "First seen" disclosure. They are also findings (`network.new-domain`, `supply-chain.new-mcp-server`), so they stay reachable from Findings.
     - **Removed:** the six tiles and the four separate findings lists.
158. **Review fixes to the redesign (2026-12-09).** These amend 156 and 157.
     - **Risk colors mean only risk.** The orange accent (hue 45) was nearly the same as HIGH (hue 40), so `--primary`, `--ring` and `--accent` are now neutral ink in both themes. International orange lives on only as `--brand`, used by the logo alone. Amber highlights on the Tools page became neutral, with a warning icon.
     - **One primary button per page.** Per-row actions are neutral: whole Overview top-finding rows link to the replay with a subtle chevron, and "Open in replay" in a Findings detail is an outline button.
     - **Overview and Findings agree on counts.** The overview's window is in the URL (`/?days=7`; 30 is the default and leaves the query out). "See all N findings" links to `/findings?min=low&days=…`, because the overview's totals leave out `info`; N is the sum of the four tiles. Findings gained a "Low and above" option for that link.
     - **Top findings say shared context once.** When every row has the same agent or project, a line above the list says it ("All by Claude Code in acme-api") and the rows leave it out. Each row's subtitle is labeled "Session: …".
     - **Shared form controls** (`components/ui/Field.tsx`): `TextInput`, `Select` and `Segmented`, used by Sessions, Files, Search and the Findings filters. Sessions, Files and Search use `PageHeader`.
     - **Counts use `plural()`/`noun()`** from `lib/format.ts` everywhere a number meets a noun.
     - **Platform-aware shortcut label:** "⌘K" on Apple platforms, "Ctrl K" elsewhere (`modKey` in `lib/hotkeys.ts`). The handler already accepted both.
159. **`GET /api/v1/files` returns `risk_max` (2026-12-09).** This amends the redesign's "no API changes": a file's severity can't be derived on the client, because findings don't carry file paths. The value is the most severe finding on any event that touched the file, computed in the shared read query by joining risk tags pre-folded per event, so touch counts aren't inflated. It needs no migration and works on SQLite and Postgres alike. Project-relative paths stay client-side: the longest session `project_path` that contains the file wins, matched on whole path segments.
160. **Second review fixes (2026-12-09).** These amend 158 and 159.
     - **Sessions columns:** rows are virtualized and each one is its own grid, so tracks stay fixed (content-sized `auto` tracks wouldn't line up), but the small columns are sized tightly to their content and appear as the screen widens: Actions and Files from `md`, Duration from `lg`, Model and Cost from `xl`. Session flexes and is always the widest. Every truncated text ends in an ellipsis and has the full value as its `title`.
     - **Tools:** every tool shows a description status: a quiet "unchanged", or an ink badge "Description changed …". MCP servers read "linear · via Claude Code".
     - **Select adornments:** `Select` takes an `adornment` drawn inside the box, before the chevron. The Findings control info icon uses it, and it stays outside the `<label>` so the select's accessible name is unchanged.
     - **`~` paths:** Files shows paths under a home directory as `~/…`, recognized by the usual roots (`/home/<user>`, `/Users/<user>`, `/root`, `C:\Users\<user>`), because the UI doesn't know the user's home. The full path stays in the `title`.
161. **The redesign, rebased onto Phase C up to C8a (2026-12-09).**
     - **Approvals** (#145) is a top-level sidebar item next to Findings, because both are "what needs you". It's shown only when not in team mode, like its route.
     - **The policy simulator** (#146) was on the old risk feed's rule view. It now appears on Findings whenever a rule filter is set, so `/risks?rule=…` links still land on it through the redirect.
     - The Approvals page and the simulator keep their own styling for now; moving them onto the shared page header and controls is follow-up work.

## Fixes from the maintainer's hands-on test (2026-12-09)

The maintainer installed glassbox into their own Claude Code and tried enforcement by hand. These entries record what that found and how each was fixed; the open ones are listed in `docs/handoff.md`.

162. **An `ask` could let the action run unasked; now the hook never outwaits the agent, and policy changes update installed hooks.**
     - **What happened:** the hooks were installed while every rule observed, so the pre-tool hook had Claude Code's 5 s timeout and no fail-closed switch. A rule was then set to `ask`, and nothing else was done; `policy set` only printed a reminder to re-run `install`. The hook waited up to 60 s for an approval, Claude Code killed it at 5 s, treated that as "allow", and the command ran. The request did reach the Approvals page. The done check's "timeouts deny" test installed after setting the policy, the one order that works.
     - **The hook knows its time limit:** the pre-tool hook command carries the timeout it was installed with (`--pre-timeout N`, only when a rule asks), and the approval wait stops 2 s before it. Without the flag (installed before any rule asked) the hook assumes the short default `install` wrote then: 5 s in Claude Code, 10 s elsewhere. A wait cut short ends like a normal timeout: denied, the request stays open, and a later approval lets the retry through. The agent is told that `glassbox install` would let it wait. Only pre-tool hooks carry the flag, because only they wait.
     - **`policy set` and `policy preset` update installed hooks:** for every agent whose config already has glassbox's hooks, they re-apply what `install` would write for the new policy (fail-closed, the pre-tool timeout, synchronous context hooks), keeping the binary and data directory of the existing entry, with a backup, and recording the write so `uninstall --restore-backup` still works. Agents without glassbox's hooks are left alone; when none has them, the command says to run `glassbox install`. Hand edits of `rules.toml` still need `install`; `doctor` already reported hooks that differ from the policy.
     - **Alternatives rejected:** reading the agent's settings from the hook to find its timeout (every agent and scope differs, and it would add file reads to the hook path); a state file written by `install` (it can drift from the settings it describes, while the command line is written in the same entry as the timeout); having `glassbox up` rewrite settings in the background (surprising, and `up` may not run).
     - **Tests:** a CLI test drives the maintainer's exact sequence with the real binary (install while observing, `policy set … ask`, the hook updated; back to observe, restored; a hook without the flag denies within its 5 s and keeps the request), and a hooks test checks the capped wait, the reused request and the late grant.
     - **Also:** `policy set` and `policy preset` create the data directory (owner-only) instead of failing with "No such file or directory" on a new machine, and the CLI tests point `CLAUDE_CONFIG_DIR` into their own folder, because `policy set` now edits installed hooks and must never reach a developer's real ones.
163. **Self-protection fills in variables a command line assigns literal values.**
     - **What happened:** `G=glass; B=box; "$HOME/.cargo/bin/${G}${B}" pause --for 1m` paused enforcement: the guard saw a program called `${g}${b}`. The bypass catalog listed "build the target at runtime (variables)" as missed, but this simple form needs no runtime.
     - **The fix:** the lexer gained `split_words` (each simple command's words with quotes removed, assignments kept; `split` is now that plus normalization, unchanged for every caller). The guard collects `NAME=value` assignments, including after `export`, `declare`, `typeset`, `local` and `readonly`, whose values are literal once earlier ones are filled in. It fills `$NAME` and `${NAME}` into the line, and checks that version as well as the original (POSIX shells only).
     - **On purpose an over-approximation:** order and scope are ignored (`A=x cmd` and pipelines included), so the extra check can only add blocks. At most 64 variables and 4096 bytes per value, inside the existing analysis budget.
     - **Still missed, and documented:** values computed at runtime (`$(…)`, backticks), variables set elsewhere, scripts run later, and PowerShell variables.
164. **The data directory starts owner-only whichever command creates it; `doctor` no longer contradicts itself.**
     - **What happened:** `glassbox install` was the first command to run, and it created the data directory with `create_dir_all` (mode 755 under the usual umask) to record the install. `doctor` then reported "readable by other users (mode 755)" and, right after, "Data directory … is private", because the second line was printed unconditionally.
     - **The fix:** `integrity::record_install` and `install`'s record of what it wrote go through `DataDir::ensure()` (create, then restrict to the owner), as `policy set` does since #162. `doctor` says "is private" only when none of the files it checks is readable by others.
     - **Test:** each of `install`, `policy test`, `policy set`, `pause`, `doctor` and a first hook call, run against a missing data directory, leaves it at 0700; a loosened directory is failed, and not also called private.
165. **glassbox's own read-only queries don't count as touching the paths they ask about.**
     - **What happened:** `glassbox policy test --read` with a private-key path was blocked by `secret-read.ssh` at `block`: the rule engine treated every operand of a shell command as a path it touches, though `policy test` never opens it. (The same rule later blocked writing this entry from a shell, because its text named such a path.)
     - **The fix:** for `glassbox policy test` and `glassbox search` (and the pre-rename `blackbox`), operands are what's asked about, not opened. Only a `--payload FILE` (or `--payload=FILE`), which `policy test` does read, still counts. Other commands on the same line are unaffected, so a `cat` of a key after a `policy test` is still caught. It applies wherever rules read shell commands: the hook, the importer and the simulator.
     - **Why not wider:** other glassbox subcommands that take files (`policy simulate --policy`, `evidence verify`, `export --output`) do open or write them, so they keep the usual treatment. Text that merely mentions a key path in other commands (a heredoc, an `echo`) is still matched: telling text from a path in arbitrary commands is out of reach for a lexer, and a false block there is the safe side.
166. **Yanked crates replaced by their next patch releases.** `cargo install` warned that `Cargo.lock` pinned yanked versions: `serde`/`serde_core`/`serde_derive` 1.0.229, `sha2` 0.11.2 and `pin-project-lite` 0.2.18. They are now 1.0.230, 0.11.3 and 0.2.19 (`cargo update -p`, nothing else moved), and the workspace minimums for `serde` and `sha2` no longer name yanked versions. `cargo-deny` treats yanked crates as a warning by default, which is why CI stayed green.
167. **The CI latency gate measures once more before failing.** `main` went red on the macOS hook-latency job: the 500-result provenance case measured a p99 of 64.8 ms against the 60 ms gate. The same code measured 8.4, 14.4 and 27.2 ms on the runs before it, and even the fast path's median varied from 4.4 to 10.2 ms: noise from shared runners, not a regression. The gate stays at 60 ms on every OS, but a run over it is measured once more, and the job fails only if both are over. Both tables go to the job summary. Rejected: a higher macOS-only gate, which would hide real regressions there too.
168. **The UI can read glassbox's own decisions and integrity events (API; the UI follows).**
     - **What happened:** in the session replay, calls the hook blocked or asked about looked like ordinary tool errors: no marker, rule, reason or approval outcome, and integrity events (such as a pause) were nowhere. The importer already stored every receipt in `decisions`, `approvals` and `integrity_events`; nothing served them. The plan had promised a decision summary on events and endpoints for decisions and integrity events; the done check didn't test for them.
     - **The API:** `GET /api/v1/sessions/{id}/decisions` returns the session's decisions in time order, each linked to its tool call (`event_id`) once imported, with the rules, message, guidance, whether it was enforced or paused, any fail mode, and, for an `ask`, how the approval ended (the last step and the answer). It also returns the session's integrity events. `GET /api/v1/integrity` returns the latest integrity events. Both are read-only, through the same backend interface as every read.
     - **A separate endpoint, not a field on events:** the event page query stays as it is (shared with Postgres), and the UI fetches decisions once per session.
     - **Team mode, follow-up:** the team server keeps synced receipts as JSON bodies in `team_receipts`. The new read methods default to empty there, as before, rather than add Postgres code that can't be tested on the machine where this was written.
169. **The local UI says when an approval is waiting, on every page.**
     - **What happened:** a request reached the Approvals page and nobody saw it: the sidebar had no count, nothing on other pages mentioned it, and the desktop notification didn't arrive every time (`glassbox up` checks inside its watch loop, and macOS shows `osascript` notifications as brief, silenceable banners).
     - **The fix:** the shell polls the Approvals page's own query (the same cache key, every 3 s, local mode only) and shows the count three ways: a badge on the sidebar's Approvals item (its accessible name says how many are waiting; a dot on the narrow icon rail), the tab title (`(1) glassbox`), and a banner on every page but Approvals with the newest request's agent and action and a Review link. The action is agent-influenced, so it's rendered as text only, and the approval code is never in the banner.
     - **Not changed:** the team server's approvals, which have their own page and Slack link (#153).
170. **The session replay shows glassbox's decisions on their events, and the overview shows integrity events.**
     - **On each event:** a note above the risk findings says what glassbox did, with the rules, the message and the guidance the agent got: "Blocked by glassbox"; for an `ask`, how it ended ("Asked, then approved (once)", "Asked, then denied", "Asked, no answer in time: denied", "Asked, but nobody could be asked"); "glassbox warned" or "guided the agent"; "Detected after the action, not prevented"; "Enforcement paused: would have blocked"; and glassbox's own failures (fail open or closed). Decisions that only observed show nothing.
     - **On the session:** a line under the header counts the decisions ("glassbox in this session: 2 blocked · 1 asked"), lists the session's integrity events, and keeps decisions not linked to an event yet behind a disclosure.
     - **On the overview:** an "Integrity events" section lists the latest five (pause, resume, hook removed or restored, policy fallback, session history reset), linked to their session; it's hidden when there are none.
     - **Robustness:** the fetchers treat a missing list as empty, so a server without the endpoint (or the team server, which returns empty lists for now, #168) never breaks the replay. Everything agent-influenced (the action summary) and glassbox's own text are rendered as text.
171. **Heredoc bodies can trip self-protection (open).** While fixing these findings with glassbox's hooks installed, a shell command that fed Python a heredoc was blocked: the shell lexer doesn't know heredocs, so it read the body as words, and a word holding both a `/**` comment and the text "glassbox" looked like a glob that could match glassbox's files. A false block is the safe side, and writing the file with the agent's edit tool works. A fix would teach the lexer `<<WORD` … `WORD` (and `<<-`, `<<'WORD'`) so the body is one opaque word, without letting a quoted heredoc hide a real command (`bash <<EOF … EOF` must still be read as commands).
172. **The Playwright search test finds the search box by its label.** It looked the box up by its placeholder ("Search everything…"), which the UI redesign reworded, so it timed out on CI. It now uses the box's accessible label ("Search all sessions"), which says what the box is for and changes less often. Not run locally (it needs Playwright's own Chromium); CI's end-to-end job confirms it.

## Rename to helmlock (2026-12-12)

173. **The product is now helmlock (helmlock.dev). Every user-facing name changes. Every earlier name keeps working where an install left it. Storage and crypto identifiers keep their old strings** (`docs/RENAMING.md`).
     - **Names:**
       - command, crate and npm package `helmlock`, with `create-helmlock` and the `@helmlock` npm scope reserved;
       - the workspace crates `helmlock-*`;
       - Homebrew `helmlock/homebrew-tap`; image `ghcr.io/helmlock/helmlock`;
       - repository `github.com/helmlock/helmlock`; site and docs at helmlock.dev; contacts security@ and support@helmlock.dev;
       - environment variables `HELMLOCK_*`.

       The cargo-dist config keeps the unscoped `helmlock` npm package; per-platform packages are a later change.
     - **One list of earlier names:** `product::LEGACY_NAMES = ["glassbox", "blackbox"]`, newest first, with `is_product_name` and `mentions_product`. Every compatibility check goes through it, so the next rename is a one-line change there.
     - **Environment variables:** every `HELMLOCK_*` read falls back to `GLASSBOX_*` (`product::env_var_os`), with one stderr line per variable and process.
       - The hook stays silent (`quiet_deprecations`), because its stderr can reach the agent.
       - The team server's `--listen`, `--public-url` and `--allow-private-destinations` lost clap's `env =` attributes, because clap reads only one name. They're resolved by hand with the fallback, with the same defaults.
     - **Kept, never renamed:** Postgres identifiers (`glassbox_control`, `glassbox_org_*`, the `glassbox.*` settings in row-level security), the AEAD labels for content encrypted at rest, and the MAC and signature labels of approval, pause, session-context and team-answer data.
       - These strings are part of stored data. Changing them would make existing team databases unreadable and flag existing local state as tampered.
       - Each is marked in the code and listed in `RENAMING.md`.
     - **Retiring files named after the product:** Copilot CLI runs every file in its hooks folder. So `install` takes glassbox's entries out of an old `glassbox.json`, and deletes it if nothing else is left; `install --managed` does the same for the drop-in files. Other agents keep hooks in shared files, where recognizing the old command is enough.
     - **Evidence bundles:** the format becomes `helmlock-evidence`. Both verifiers accept `glassbox-evidence` too. The old committed fixture stays, as `legacy-glassbox-bundle.json`, as the test.
     - **Self-protection** covers earlier names' default data directories when they exist, a project's `.glassbox` and `.blackbox` folders, and the old commands and processes.
     - **Not changed:**
       - the dev container's compose project and workspace path (renaming them orphans the volumes; `RENAMING.md` says how);
       - this clone's `origin`, which stays until the maintainer transfers the repository;
       - CODEOWNERS: there was none, and owners need real GitHub handles, which are the maintainer's to choose.
     - **The safety scanner** allows `security@helmlock.dev` and `support@helmlock.dev` exactly, not the whole domain (its own commit).

## Public-safety scan: commit identities (2026-12-12)

174. **Commit identities are no longer a finding.** A teammate's merge through GitHub's button (a real email, a local timezone) blocked every push, because the history scan treated other people's identities as leaks. A real email on a commit is normal on GitHub, and contributors' identities are their own business.
     - History and range scans don't check identities any more.
     - Commits made in this clone only get a **warning** (not a block) for a public email or a non-UTC timezone, so the maintainer's own details can't slip in unnoticed. The maintainer's clone keeps committing with the noreply address and `TZ=UTC`.
     - File contents are scanned as before: secrets, personal paths, email addresses in files, and the maintainer's own patterns.

## Detection v2: the plan (2026-12-12)

175. **Detection v2 upgrades helmlock's detection logic in seven milestones** (`docs/plan-detection-v2.md`, approved 2026-12-12):
     - D0: the plan, and MITRE ATLAS in the controls catalog;
     - D1: a data-driven secrets engine with a keyword prefilter, entropy and about 100 curated types;
     - D2: `classes` and `origin` on events;
     - D3: persistence, privilege-escalation, credential-access, reconnaissance, security-bypass, database and supply-chain rules;
     - D4: lethal trifecta, memory poisoning, runaway limits, PII;
     - D5: skills and plugins scanning;
     - D6: a scored detection corpus with per-rule precision and recall thresholds in CI.

     Quality over count: no rule without an explanation, controls, and positive and negative cases.
     - **MITRE ATLAS** is the third verified framework in `controls.toml`: 22 techniques, checked against MITRE's published data (`atlas-data`, v2026.11, format 6.2.0).
       - The current release renamed several techniques and dropped two older ids (AML.T0057, AML.T0104), so the ids were checked against v2026.11, not the older 5.x file.
       - Titles are MITRE's technique names, because those are the identifiers.
     - **Secret patterns** are our own. Where one is adapted from gitleaks (MIT), its license and attribution go into `NOTICE` and the secrets data file, as the license requires.
     - **One-time edit of history docs:** passages in `docs/research/phase-c.md`, `docs/plan-phase-c.md`, `docs/status.md` and two earlier entries here (#128, #134) were reworded to describe other tools in generic terms. This is the only exception to "append-only"; the git history is unchanged.
