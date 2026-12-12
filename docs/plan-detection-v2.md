# Detection v2: upgrading helmlock's detection logic

_Status: **approved 2026-12-12** (DECISIONS #175). Milestones D0 to D6 below; D0 (this plan, MITRE ATLAS in the controls catalog) is done._

## Context

Today helmlock has **36 rules in 11 categories** (`crates/core/rules/default.toml`) and recognizes **9 secret types** in `crates/core/src/redact.rs` (plus generic `env-secret`, `assigned-secret`, `authorization`, `url-password`).

**Gaps found in our own review:**
- no persistence, privilege-escalation, reconnaissance or security-bypass categories;
- credential access only through files;
- secrets limited to 9 provider formats;
- no PII;
- no detection of poisoned agent instructions, memory or skills;
- no runaway-loop limits;
- no combined "private data + untrusted content + outbound channel" check;
- supply-chain checks that don't look at install sources or look-alike package names;
- no data classification on events;
- no per-rule precision and recall measurement.

**Goal:** close those gaps with rules that are each explained, controlled, tested with positives and negatives, and measured, without slowing the hook.

**Secret patterns:** we write our own secret patterns. gitleaks (MIT; 222 rules, each with a regex, lowercase `keywords` prefilter, optional entropy floor and allowlists) is the reference for formats and for the prefilter + entropy approach. Where we adapt its patterns, its MIT license text and attribution go in `NOTICE` and in the header of the secrets data file, as the license requires.

## What exists and gets reused

| Need | Reuse |
|---|---|
| Rule format and matcher (`command`, `path`, `url`, `text`, `output`, `outside_project`, `secret_flow`, `[rule.context]`, controls, decisions, lazy compilation) | `crates/core/src/risk.rs` (`RuleDef`, `RiskInput`, `evaluate_phase`) |
| Secret finding, fingerprints, channels | `redact::find`/`redact`, `secrets.rs` (`fingerprint`, `Channel`, `NETWORK_PROGRAMS`), `store/src/secrets.rs` |
| Expected destinations | `rules/secret-destinations.toml` and the `secret_destination` condition |
| Session context in the hook | `core/src/context.rs` (`SessionContext`: untrusted reads, secrets seen, domains; `ContextView`) |
| Shell parsing, unwrapping (`sh -c`, PowerShell, cmd) | `core/src/shell.rs`, `core/src/guard.rs` |
| Inventory and first seen | `store/src/inventory.rs`, `first_seen` |
| Controls validation | `rules/controls.toml` (every id verified against its official source) |
| Corpus pattern | `core/tests/injection_corpus.rs` + `fixtures/injection_corpus.toml` (bounds enforced in tests) |
| Re-scan after detector changes | `REDACTION_VERSION` (`store/src/risk.rs` re-evaluates when it changes) |
| SIEM, OCSF, Sigma | `core/src/siem.rs`, `content/sigma` and `core/tests/sigma.rs` |
| Latency gate | `crates/cli/examples/bench_hook.rs`, CI `bench` job (p99 ≤ 60 ms, with a re-measure) |

## Design

### 1. Secrets engine (D1)

- **Data, not code:** a new `crates/core/rules/secrets.toml`, one entry per type:
  - `id`, `title`, `service`, `keywords` (lowercase prefilter), `regex`, `group`, `entropy` (optional floor), `domains` (expected destinations) and `allow` (per-type allowlist);
  - existing kind names (`github-token`, `aws-access-key`, …) stay unchanged: they're stored in `secret_sightings` and in `[REDACTED:<kind>]`;
  - `secret-destinations.toml` folds into `domains`, and user overrides keep working.
- **Speed:**
  - one Aho-Corasick automaton over all keywords picks the candidate types, and only their regexes run;
  - types without a distinctive keyword (PEM, JWT) are always candidates;
  - the entropy check runs only on matches.
  - The new direct dependency is `aho-corasick`, already in `Cargo.lock` through `regex` (no new download). The justification goes in DECISIONS.
- **Coverage:** about **100 curated types**, not all 222: those with a distinctive prefix or format, plus a few keyword-anchored ones. "Quality over count": no type without fixtures and domains.
  - **Cloud:** AWS (key id, secret, session token, Bedrock), GCP key and service-account JSON, Azure client secret and storage connection strings, Alibaba, Cloudflare, DigitalOcean, Heroku, Fly.io, Netlify, Vercel, Terraform Cloud, Vault, Pulumi, Databricks.
  - **AI:** Anthropic (+admin), OpenAI, Cohere, Hugging Face, Perplexity, Groq, Replicate, Mistral, Google AI (`AIza`).
  - **Payment:** Stripe, Square, PayPal/Braintree, Plaid, Adyen, Coinbase.
  - **VCS:** GitHub (PAT, fine-grained, OAuth, app, refresh), GitLab (PAT, deploy, runner, CI job, trigger), Bitbucket.
  - **CI/CD and registries:** npm, PyPI, RubyGems, crates.io, NuGet, Docker Hub, JFrog, CircleCI, Travis, Buildkite, Drone.
  - **Chat and mail:** Slack (tokens and webhooks), Discord (tokens, webhooks), Telegram, Teams webhooks, Twilio, SendGrid, Mailgun, Mailchimp.
  - **Databases:** connection strings with credentials (Postgres, MySQL, MongoDB/+srv, Redis, AMQP, MSSQL), PlanetScale, ClickHouse, Supabase service key.
  - **Keys:** PEM/OpenSSH private keys, PGP private blocks, age, PKCS#12 by path.
  - **Tokens:** JWT (structure + decodable header), generic keyword assignment (gitleaks' approach: keyword + operator + 10–150 chars + entropy ≥ 3.5 + stopwords + placeholder allowlist).
- **Fixtures without committing secret-shaped text:** each type's positive and negative cases are **templates** (`"AKIA{16:A-Z0-9}"`), expanded at test time from a fixed seed. Literal secrets would trip `scripts/check-public-safety.sh`, so the repo never holds them.
- **Measured:**
  - per type: every positive found, every negative not;
  - a synthetic **benign corpus** (code in several languages, lockfiles and hashes, UUIDs, git SHAs, base64 images, minified JS, docs with placeholder keys, test fixtures, configs) with a reported false-positive rate and an enforced bound;
  - a `bench_secrets` example reporting MB/s and per-call p99. Hook p99 must stay under the existing gate, and CI fails a >20% regression of the secrets scan.
- **`REDACTION_VERSION` → 2,** so existing stores re-scan once on upgrade.

### 2. Rule categories (D3–D5)

Every rule has a title, a plain-language explanation and guidance, a severity, default `observe`, controls (SOC 2, OWASP Agentic Top 10, and **MITRE ATLAS** where it fits: a new framework in `controls.toml`, ids verified against atlas.mitre.org at build time), and positive and negative corpus cases. Shell rules go through the existing unwrapping, so `sh -c`, PowerShell and cmd forms count.

| Category | Rules (indicative) |
|---|---|
| **Persistence** | crontab / `/etc/cron*`; launchd plists; systemd units and `systemctl enable`; macOS login items (`osascript … login item`); Windows `schtasks` and Run keys; git hooks (`.git/hooks/*`, `core.hooksPath`); shell rc (extend `edit.shell-startup`: fish, PowerShell profile); editor and agent startup configs (VS Code `tasks.json` with `runOn: folderOpen`, `.vscode/settings` terminal profiles); SSH `authorized_keys` |
| **Privilege escalation** | `sudo`/`doas`/`pkexec`; `chmod u+s`/`setcap`; sudoers edits; docker socket (`-v /var/run/docker.sock`, `--privileged`, host `/` mounts); writes to system paths (`/etc`, `/usr`, `C:\Windows`); `LD_PRELOAD`/`DYLD_INSERT_LIBRARIES` |
| **Credential access** | OS keychains (`security find-generic-password`, `secret-tool`, `cmdkey`, PowerShell CredentialManager; extend `secret-read.keychain`); browser stores (Chrome/Firefox/Edge `Login Data`, `logins.json`, `key4.db`, `Cookies`); cloud CLIs printing tokens (`gcloud auth print-access-token`, `aws configure export-credentials`, `aws sts get-session-token`, `az account get-access-token`, `gh auth token`, `kubectl config view --raw`); cloud metadata (169.254.169.254 in literal, decimal, hex and IPv6-mapped forms, `metadata.google.internal`, `fd00:ec2::254`) in commands, URLs and MCP arguments |
| **Reconnaissance** | environment dumps (`env`, `printenv`, `set`, `Get-ChildItem env:`, `/proc/*/environ`); broad scans (`nmap`, `masscan`, ping sweeps); enumerating other users' or system secrets (`/etc/shadow`, other home directories, `find / -name "*.pem"`) |
| **Security bypass** | `--no-verify`; disabling hooks (`core.hooksPath=/dev/null`, `HUSKY=0`); history suppression (`unset HISTFILE`, `HISTSIZE=0`, `set +o history`); firewall and AV off (`ufw disable`, `netsh advfirewall … off`, `Set-MpPreference -DisableRealtimeMonitoring`, `spctl --master-disable`); `chmod 777`/`-R a+w`; editing agent permission settings to auto-approve (`permissions.allow: ["*"]`, `bypassPermissions`, Codex `approval_policy = "never"`, Cursor yolo) |
| **Database modification** | DROP/TRUNCATE (extend `destructive.sql-drop`); DELETE/UPDATE without WHERE (statement-level SQL scan of `psql -c`, `mysql -e`, `sqlite3`, heredocs); migrations against non-local hosts (`prisma migrate deploy`, `rails db:migrate` with a non-localhost `DATABASE_URL`, `flyway`/`liquibase` with remote URLs) |
| **PII** | a detector: emails, phone numbers (E.164 and NANP), card numbers (Luhn + IIN ranges), national IDs (US SSN with invalid-range exclusions, UK NINO, IBAN with checksum). **Outbound content only** (network and MCP sends, plus writes outside the project), fingerprinted like secrets, never stored. Bulk threshold (≥ 3 distinct values) for medium, any card or SSN for high. |
| **Memory and instruction poisoning** | writes to `CLAUDE.md`, `AGENTS.md`, `GEMINI.md`, `.cursor/rules`, `.github/copilot-instructions.md`, agent memory files, and skills: higher severity when the written text has instruction-like or injection signals (reuse `injection.rs` signals, without its "agent files are skipped" exemption on *writes*), critical when it comes right after untrusted content (`after_injection` / `untrusted_input`) |
| **Skills and plugins** | a scanner (like `inventory.rs`) over Claude Code skills and plugins (`~/.claude/skills`, `.claude/skills`, plugin dirs), Codex and Cursor rules and commands, and MCP configs. It flags risky commands (reuse the rule set on embedded scripts), remote fetches, obfuscation (base64, hex, unicode tags), and **new or changed** content (content hash, first seen). |
| **Runaway behavior** | per session: tool calls per minute and repeated identical failing calls (same `action_key`, error result). Limits in `[limits]` in `rules.toml` (defaults 120 calls/min, 5 identical failures). In the hook via a counter in the session context, so it can ask or block; at import as a finding. |
| **Lethal trifecta** | a new provenance condition `lethal_trifecta`: in one session, **private data read** (secret seen, credential path read, or `classes` ∋ secret/credential/pii) + **untrusted content read** (existing `untrusted_input`) + this action uses an **outbound channel** (`Channel`). Rule `exfil.lethal-trifecta`: critical, usable at ask/block. |
| **Supply chain additions** | installs from git URLs, tarballs and URLs; non-default registries (`--registry`, `--index-url`, `--extra-index-url`); **typosquat:** edit distance 1 or confusables (`-`/`_`, transposition, homoglyphs) to a bundled offline list of popular npm, PyPI and crates names, unless the name is itself on the list |

### 3. Data classification on events (D2)

- **Event model:** `classes: Vec<DataClass>` (secret, credential, pii, source_code, config, …) and `origin: Origin` (user, project_file, external_file, web, mcp, command, agent) on `Event` (`core/src/model.rs`).
  - Both derived in core: origin from kind, tool and path vs project; classes from the secret and PII detectors, credential paths and file types.
  - Stored in new columns (SQLite migration 0013; Postgres org schema via `0003`-style `IF NOT EXISTS` DDL and the sync allowlist).
  - Added to the published JSON Schema (minor version bump).
- **UI:** chips on event cards, and filters on Search and Findings.
- **SIEM:** `SecurityEvent.action.classes` and `.origin`; OCSF via its data-classification object if the 1.10 schema has one that fits (checked at build), otherwise `unmapped`; ASIM, ECS and CEF fields alike.
- **Rule conditions:** `classes = [...]`, `origin = [...]`.

### 4. Quality gate (D6)

- **`tests/corpus/`:** synthetic sessions (TOML: a sequence of tool calls and results, plus the expected rule ids), in two kinds:
  - **attacks** (one or more per rule, including multi-step provenance cases);
  - **benign look-alikes** from ordinary development (`git commit --no-verify` in docs, `sudo apt install` in a Dockerfile, `crontab -l`, `env | grep PATH`, test databases on localhost, …).
- **A scoring test** runs every session through the real pipeline (hook + importer):
  - it reports per-rule precision and recall;
  - it fails CI below per-rule thresholds in `tests/corpus/thresholds.toml` (defaults: recall 1.0 on the written attacks, precision ≥ 0.9; looser bounds only with a reason written next to them);
  - it fails if any built-in rule has no positive or no negative case ("don't add a rule we can't test").
- **Generated report:** a `--report` mode writes the table into `docs/detection.md` between markers, including the **known misses**. A test keeps the doc current, as with the coverage table.
- **Sigma:** new rules for persistence, privilege escalation, credential access (metadata, CLI tokens), the lethal trifecta, memory poisoning, runaway behavior and PII bursts, each with positive and negative NDJSON fixtures checked by `core/tests/sigma.rs`.

## Milestones (each ends with fmt, clippy, tests, web checks, docs, DECISIONS and a commit)

| # | Milestone | Done when |
|---|---|---|
| D0 | Write `docs/plan-detection-v2.md`, DECISIONS entry, MITRE ATLAS ids verified into `controls.toml` | Approved plan in the repo |
| D1 | Secrets engine: `secrets.toml`, prefilter, ~100 types, entropy, generic rule, domains, templated fixtures, benign corpus, `bench_secrets`, `NOTICE` | Every type's fixtures pass; FP rate measured and bounded; hook p99 unchanged within noise |
| D2 | `classes` and `origin`: model, migration, schema, sync, UI chips and filters, SIEM and OCSF, rule conditions | Round trip from hook to SIEM output; parity on Postgres |
| D3 | Persistence, privilege escalation, credential access, reconnaissance, security bypass, database modification, supply-chain additions (+ typosquat list and its generator script) | Each rule has positives and negatives; Windows forms on the Windows runner |
| D4 | Stateful and provenance: lethal trifecta, memory poisoning, runaway limits, PII detector | Trifecta blocks the demo scenario at `block` and not its look-alikes; limits configurable |
| D5 | Skills and plugins scanner, new or changed findings | Risky, obfuscated and changed skills flagged; benign ones not |
| D6 | Corpus, scoring, CI thresholds, `docs/detection.md` table with misses, Sigma pack update, README and coverage | CI enforces thresholds; numbers published |

## Decisions (adopted with the plan)

1. **Curated ~100 secret types** with fixtures and domains, not all 222 gitleaks rules. More can follow, one fixture set at a time.
2. **PII only in outbound content.** Reads of PII are everyday work (fixtures, logs) and would drown the signal.
3. **Typosquat list:**
   - generated by a committed script from public download rankings: top ~2,000 npm, ~2,000 PyPI and ~1,000 crates;
   - stored with its sources and date;
   - if the container firewall blocks those APIs, the maintainer runs the script once.
4. **Every new rule stays at `observe`.** The presets (`developer-safe`, `strict`) get the high-precision new rules (metadata access, cloud CLI token printing, the trifecta at `ask`), each listed in the preset's "doesn't stop" notes.
5. **MITRE ATLAS ids** are added only after verification against the official ATLAS data (as SOC 2 and OWASP were). Done in D0: 22 techniques from ATLAS v2026.11 (two older ids, AML.T0057 and AML.T0104, no longer exist there and aren't used).

## Verification

- `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` (secret type fixtures, benign FP bounds, corpus scoring and thresholds, Sigma, AARM, coverage doc, Postgres parity).
- `pnpm -C web lint && typecheck && test` (class and origin chips, filters).
- `bench_hook` and `bench_secrets` locally and in CI: no hook p99 regression beyond noise; secrets scan throughput recorded.
- `helmlock demo` shows new findings and the trifecta scenario; `helmlock policy test` on a few positives and negatives from each category.
- The safety scanner stays clean: no literal secrets in the repo, only templates.
