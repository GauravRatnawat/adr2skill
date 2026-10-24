# adr2skill

Turn architecture decisions into agent skills. Build offline. Check skill choice with live model eval.

Rust CLI. No runtime dependencies. Repo private for now. Public release later.

## Install

```bash
# Local clone
cargo install --path .

# Private remote, needs GitHub read access
cargo install --git https://github.com/GauravRatnawat/adr2skill
```

## Convert local ADRs

Install CLI from this checkout first:

```bash
cargo install --path .
```

Then run from project where agent will work. Replace `/path/to/local-adrs` with folder holding ADR Markdown files:

```bash
cd /path/to/my-project
adr2skill build /path/to/local-adrs .claude/skills
adr2skill check /path/to/local-adrs .claude/skills
```

Claude Code finds generated project skills under `.claude/skills`. For Codex, use `.agents/skills` instead. Restart agent session after build so it sees new skills. Ask relevant task, such as `Read applicable architecture skills, then plan database migration.` Agent chooses skills from names and descriptions; no promise every task loads one.

Input scan reads only immediate `*.md` files. No recursive scan. Point at actual ADR folder, not repo root. Keep index, README and template files outside input folder; CLI treats ordinary Markdown as active input too. Review generated decisions before use. Edit ADR, then rebuild; direct skill edits block safe rebuild.

## Convert ADRs from GitHub

CLI takes local folders, not GitHub URLs. Clone source repo first. Replace uppercase placeholders with real repo, reviewed commit SHA, and ADR subfolder:

```bash
git clone https://github.com/YOUR_ORG/YOUR_ADR_REPO.git adr-source
git -C adr-source checkout REVIEWED_COMMIT_SHA

adr2skill build adr-source/docs/adr /path/to/my-project/.claude/skills
adr2skill check adr-source/docs/adr /path/to/my-project/.claude/skills
```

Private source repo needs your Git read access. Generator runs offline after clone. Keep source checkout at same path for later rebuilds. Record source URL and reviewed commit in your project; generated metadata records ADR filename and hash, not remote URL or Git commit. Review source terms before sharing generated skills.

To review upstream change, fetch and switch same checkout to next reviewed commit:

```bash
git -C adr-source fetch origin
git -C adr-source checkout NEXT_REVIEWED_COMMIT_SHA
adr2skill check adr-source/docs/adr /path/to/my-project/.claude/skills
```

Drift makes check exit 1. Review changed ADRs, then run same `build` command again. Build updates intact generated skills and removes intact retired skills. Keep expected drift check separate from shell chain using `&&`, since exit 1 would stop rebuild. No automatic fetch, watcher, or remote update by CLI.

## Use in agent-control

Example below uses project named `agent-control` and proposed package named `engineering`. Paths and manifest are generic examples. Follow your project's own package, authoring, licence, and release rules.

From your checkout, set source ADR folder. Source can live in same repo, separate local folder, or GitHub checkout made above. `docs/adr` below is example path:

```bash
cd /path/to/agent-control
ADR_DIR="$PWD/docs/adr"
# Or: ADR_DIR="/path/to/adr-source/docs/adr"

adr2skill build "$ADR_DIR" packages/engineering/.apm/skills
adr2skill check "$ADR_DIR" packages/engineering/.apm/skills
```

For new package, create `packages/engineering/apm.yml`. Replace author, version and licence with values fit for your source:

```yaml
name: engineering-skills
version: 0.1.0
description: Architecture rules for code work.
author: YOUR_ORG
license: MIT
includes: auto
dependencies:
  apm: []
  mcp: []
```

MIT above is example, not permission to relicense source ADRs. Source terms must allow chosen package licence. Generator's custom ADR fields do not replace your project's provenance rules. Review generated descriptions and decisions against project authoring rules. Hand edits need manual merge on later rebuild; unchanged-output check will flag them.

Generate package lockfile through APM:

```bash
cd packages/engineering
apm install --target claude,codex
```

Review generated `.apm/skills`, package manifest and APM-generated lockfile. Run your project's validation, then submit through normal PR and release flow. Include source ADRs if they belong in same repo. Keep generated marketplace output under your existing release tooling.

For local consumer smoke before merge, add source package to consumer project's `apm.yml`, then install:

```yaml
dependencies:
  apm:
    - /absolute/path/to/agent-control/packages/engineering
```

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
```

Merge dependency entry into existing manifest; keep other entries. Consumer gets Claude skills under `.claude/skills` and shared Codex skills under `.agents/skills`. Run ADR freshness check in source checkout, rebuild and review there, then update consumer package. For team use, install reviewed package through your project's chosen distribution flow. Installing adr2skill alone does not install your team's skills.

## Build

```bash
adr2skill build docs/decisions .claude/skills
adr2skill build docs/decisions .agents/skills
```

Reads Markdown files in one folder. Each active ADR becomes `<skills-dir>/<name>/SKILL.md`. Prints names written. Missing input or output clash returns nonzero exit.

| Input | Skill keeps |
| --- | --- |
| MADR | Decision Outcome and its subsections |
| Nygard | Decision and Consequences. Drops numeric title prefix |
| Y statement | Paragraph containing `we decided for` |
| Other Markdown | Whole body as fallback. Check result by hand |

Reads status from YAML header, Status heading, or leading body metadata. Superseded, rejected, and deprecated ADRs skipped. Quoted values and letter case handled. Draft or missing status still included. Caller must choose source docs fit to use.

Name uses ASCII slug from title, then filename, then `adr`. Name capped at 64 chars. Duplicate names fail before writes. Source files stay untouched.

Builder marks output ownership. Next build removes stale generated skill files from same source folder when ADR retires, disappears, or gets renamed. Hand written or edited files cause clash error and stay untouched. Unrelated skill files stay intact. Output root and direct skill/file symlinks refused. Avoid changing output tree while build runs.

First rebuild over older, unmarked output fails safely. Move old generated folders aside first, then build again. No automatic takeover.

## Source check

```bash
adr2skill check docs/decisions .claude/skills
```

Offline, read only. Exit 0 and `Skills current.` means current generated output matches local ADRs. Exit 1 prints drift or error. Rows: `missing` for absent skill, `stale` for changed source or generator output, `retired` for untouched owned skill whose ADR gone or inactive, `edited` for changed or unowned output at expected path. Hand edited retired skills still flagged while ownership marker remains. Unrelated skill folders ignored; direct output links refused conservatively.

Each built skill keeps custom string metadata under `metadata`:

```yaml
metadata:
  adr2skill-source: "0001-database.md"
  adr2skill-source-hash: "fnv1a64:<16 hex chars>"
  adr2skill-generator: "0.1.0"
```

Source relative to ADR input folder. Any source byte change asks rebuild, even history edit. Hash detects drift, provides no security proof. Fields belong to adr2skill, not APM or universal provenance standard. Ownership footer tied to canonical source folder; move checkout or output across machines and rebuild requires moving old generated folders aside. Check compares local files only. Fetch source repo updates first when ADRs live upstream.

## Optional APM

Build to `.apm/skills`, use `includes: auto` in `apm.yml`, then let [Microsoft APM](https://github.com/microsoft/apm) install package into Claude or Codex. Same split as llmctl: source check ours, package pins and lockfile APM's. [Working sample and tested commands](examples/apm/README.md). Rust CLI needs no APM.

## Eval

```bash
cargo run -- build examples/adr target/example-skills
cargo run -- eval target/example-skills examples/cases.txt \
  --ask "sh examples/ask-claude.sh"
```

One case per line:

```text
use-postgresql-for-service-data: Add an invoices table and migration.
none: Fix README spelling.
```

Model command gets prompt on stdin. Must return exactly one known skill name or `none`; surrounding quotes or backticks accepted. Eval prints misses and score. Exit 0 means all cases pass. Exit 1 means miss, invalid reply, bad input, or model error. Usage error exits 2. Empty cases, unknown expected names, empty or broken skill catalogues fail before calls.

Default command: `claude -p`. Use wrapper above for isolated calls with tools, hooks, and external MCP config disabled. Model login still needed. Calls can cost money. `--ask` supports single quotes, double quotes, escaped spaces, and empty quoted args. Program runs directly; no shell expansion. Example: `--ask "'/path with spaces/model' --label 'two words'"`. Bad quotes fail with clear error. Model command must terminate; caller should set timeout for unattended runs.

Eval checks **routing choice from names and descriptions**. It does not prove agents obey every decision or replace lint, tests, or code review. One task expects one skill. Tests below report measured sample results, no claim for all models or repos.

## Validation

Live model routing: **12/12 pass on both runs**, six positive tasks, six negative tasks, three sample ADRs. Final release binary checked in second run. Actual agent smoke: database task loaded generated PostgreSQL skill; README spelling task loaded none. Actual model reported `codex/gpt-6.1-sol` through local Claude runner. See [saved results](validation/results.md).

## Develop

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

31 tests cover conversion, source metadata, read-only drift checks, status forms, collisions, owned output cleanup, symlink refusal, eval validation, score errors, and large model pipes. [APM install and freshness proof](validation/apm.md) records real package checks and version limits. Live eval opt in. Unit tests need no model login.

## License

MIT. Sample docs synthetic, no company content.
