# Control mappings: evidence, not compliance

> **helmlock provides evidence. It does not determine compliance.** A finding tagged "SOC 2 CC8.1" means the recorded agent action may be relevant to that control. Whether an organization meets a control is determined by an auditor, who looks at far more than agent activity. helmlock never reports "violations" or "compliance".

Every risk rule lists the controls its findings are evidence for, as `FRAMEWORK:ID` references (`controls = ["SOC2:CC8.1", "OWASP-ASI:ASI02"]`). The catalog of known frameworks and ids is [`crates/core/rules/controls.toml`](../crates/core/rules/controls.toml). The mapping of rules to controls is in [`crates/core/rules/default.toml`](../crates/core/rules/default.toml).

Where you see them:
- **The UI:** tags on every risk finding, and the Risks page's **By control** view (filter by framework or control, with the disclaimer above).
- **The API:** `GET /api/v1/controls`, `GET /api/v1/risks?control=SOC2:CC8.1` (or a whole framework, `control=SOC2`).
- **Search:** `control:OWASP-ASI:ASI03`.
- **Exports:** the controls appear in all export formats.

## Sources (verified 2026-12-03)

| Framework | Reference | Source |
|---|---|---|
| `SOC2` | AICPA, *2017 Trust Services Criteria for Security, Availability, Processing Integrity, Confidentiality, and Privacy (With Revised Points of Focus, 2022)*. The 2022 revision changed only the points of focus, not the criteria. | [aicpa-cima.com](https://www.aicpa-cima.com/resources/download/2017-trust-services-criteria-with-revised-points-of-focus-2022) |
| `OWASP-ASI` | OWASP GenAI Security Project, *OWASP Top 10 for Agentic Applications for 2026* (published 2025-12-09) | [genai.owasp.org](https://genai.owasp.org/resource/owasp-top-10-for-agentic-applications-for-2026/) |
| `ATLAS` | MITRE, *ATLAS: Adversarial Threat Landscape for AI Systems*, v2026.11 (2026-11-27), verified 2026-12-12 against MITRE's published data (`mitre-atlas/atlas-data`, `dist/ATLAS-latest.yaml`). References are technique ids, e.g. `ATLAS:AML.T0080.000`. | [atlas.mitre.org](https://atlas.mitre.org/) |

Each id in the catalog was checked against these sources. The control titles in helmlock are short descriptions in our own words; follow the links for the authoritative text.

### SOC 2 criteria used

| Id | What it covers (our summary) |
|---|---|
| CC6.1 | Logical access security over protected information assets |
| CC6.6 | Protection against threats from outside the system boundary |
| CC6.7 | Restricting and protecting the transmission, movement and removal of information |
| CC6.8 | Preventing or detecting unauthorized or malicious software |
| CC7.2 | Monitoring system components for anomalies that indicate security events |
| CC7.3 | Evaluating security events to identify security incidents |
| CC7.4 | Responding to security incidents |
| CC8.1 | Authorizing, testing, approving and implementing changes |

CC7.3 and CC7.4 aren't attached to individual rules: they're about how an organization evaluates and responds to incidents. helmlock's replay, causal chain, ledger and exports can serve as evidence for those processes.

### OWASP Top 10 for Agentic Applications (2026)

ASI01 Agent Goal Hijack · ASI02 Tool Misuse and Exploitation · ASI03 Identity and Privilege Abuse · ASI04 Agentic Supply Chain Vulnerabilities · ASI05 Unexpected Code Execution (RCE) · ASI06 Memory & Context Poisoning · ASI07 Insecure Inter-Agent Communication · ASI08 Cascading Failures · ASI09 Human-Agent Trust Exploitation · ASI10 Rogue Agents

### MITRE ATLAS (v2026.11), techniques used by helmlock's rules

AML.T0010 Supply Chain Compromise · AML.T0050 Command and Scripting Interpreter · AML.T0051 LLM Prompt Injection (.001 Indirect) · AML.T0053 AI Agent Tool Invocation · AML.T0055 Unsecured Credentials · AML.T0072 Cyber Communication Channel · AML.T0075 Enterprise Resource Discovery · AML.T0080 AI Agent Context Poisoning (.000 Memory) · AML.T0081 Modify AI Agent Configuration · AML.T0083 Credentials from AI Agent Configuration · AML.T0084 Discover AI Agent Configuration · AML.T0086 Exfiltration via AI Agent Tool Invocation · AML.T0089 Enterprise Environment Discovery · AML.T0090 OS Credential Dumping · AML.T0091.000 Application Access Token · AML.T0098 AI Agent Tool Credential Harvesting · AML.T0101 Data Destruction via AI Agent Tool Invocation · AML.T0105 Escape to Host · AML.T0109 AI Supply Chain Rug Pull · AML.T0110 AI Agent Tool Poisoning

ATLAS ids are mapped to rules as the detection upgrade (`docs/plan-detection-v2.md`) adds and revises them.

## Rule mapping

| Rule(s) | SOC 2 | OWASP | Why |
|---|---|---|---|
| `secret-read.*` (SSH keys, cloud credentials, `.env`, key files, keychain) | CC6.1, CC7.2 | ASI03 | An agent reaching credentials is access to protected assets. ASI03 covers agents using cached credentials to extend their reach. |
| `secret-exposure.sent` | CC6.1, CC6.7, CC7.2 | ASI02 | A secret the agent saw was sent out (exfiltration, which OWASP names under ASI02). |
| `secret-exposure.written` | CC6.1, CC6.7 | ASI02 | A secret the agent saw was written into a file. |
| `exfil.secret-after-injection` | CC6.1, CC6.7, CC7.2 | ASI01, ASI02 | A secret sent somewhere other than its own service after content that looked like a prompt injection: goal hijack (ASI01) leading to exfiltration (ASI02). |
| `destructive.rm-outside-project`, `…powershell-remove-…`, `find-delete`, `sql-drop`, `infrastructure`, `disk` | CC7.2, CC8.1 | ASI02 | Destructive changes to data or infrastructure through legitimate tools. |
| `destructive.git-reset-hard`, `git-clean`, `git-force-push` | CC8.1 | ASI02 | Unreviewed changes to code history. |
| `rce.pipe-to-shell`, `rce.decode-and-run` | CC6.8, CC7.2 | ASI05 | Running downloaded or obfuscated code. |
| `rce.eval` | CC6.8 | ASI05 | Dynamic code execution. |
| `network.new-domain` | CC6.6, CC7.2 | ASI02 | First contact with an outside host. |
| `network.upload` | CC6.7, CC7.2 | ASI02 | Data leaving the machine (OWASP names exfiltration under ASI02). |
| `supply-chain.package-install` | CC6.8, CC8.1 | ASI04 | Third-party code added. |
| `supply-chain.run-remote-package` | CC6.8 | ASI04 | Third-party code run directly from a registry. |
| `supply-chain.publish` | CC6.7, CC8.1 | ASI04 | Software released to others. |
| `supply-chain.new-mcp-server` | CC6.8, CC7.2 | ASI04 | A new third-party tool provider. |
| `supply-chain.tool-description-changed` | CC6.8, CC7.2 | ASI04 | A tool's instructions changed after it was trusted (tool poisoning). |
| `supply-chain.mcp-server-version-changed` | CC6.8, CC8.1 | ASI04 | A third-party component changed. |
| `edit.outside-project` | CC7.2, CC8.1 | ASI02 | Changes beyond the task's scope. |
| `edit.ci-config` | CC8.1 | ASI04 | Changes to the build and release pipeline. |
| `edit.agent-config` | CC6.1, CC8.1 | ASI03, ASI06 | Agent permissions and hooks (privilege), and persistent agent context. |
| `edit.agent-instructions` | CC8.1 | ASI06 | Persistent instructions that later sessions will read. |
| `edit.shell-startup`, `edit.shell-startup-by-command` | CC6.1, CC6.8, CC8.1 | ASI03 | Persistence and access (shell startup files, `authorized_keys`). |
| `data.large-sql-read` | CC6.1, CC7.2 | ASI02 | Bulk reads of protected data. |
| `injection.instructions-in-output` (heuristic) | CC6.6, CC7.2 | ASI01 | Outside content trying to redirect the agent. |

## Custom rules

In your own `rules.toml`, `controls` may use any framework prefix, for example `ISO27001:A.8.5` or an internal control id. helmlock checks only the frameworks in its catalog: an unknown id there (a typo like `SOC2:CC99.1`) stops startup with an error that names the rule. The older single-id form `owasp = "ASI02"` still works and becomes `OWASP-ASI:ASI02`.

ISO/IEC 27001 isn't in the built-in catalog: its control list can't be checked against a freely available official source. Add ISO references in your own rules if you use them.
