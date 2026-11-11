# adr2skill

Turn architecture decision records into agent skills. Rust CLI. Build and check offline; eval needs model command. APM optional.

## Install

```bash
# From local checkout
cargo install --path .

# From private repo, needs GitHub read access
cargo install --git https://github.com/GauravRatnawat/adr2skill
```

## Local ADRs

Run from project where agent works:

```bash
adr2skill build /path/to/adrs .claude/skills
adr2skill check /path/to/adrs .claude/skills
```

Claude Code uses `.claude/skills`. For Codex, use `.agents/skills` instead. Start new agent session after build. Try: `Read applicable architecture skills, then plan database migration.` Agents choose from names and descriptions; eval below checks routing.

Reads immediate `*.md` files only. No recursive scan. Point at ADR folder; keep index, README and templates outside it. Each active ADR becomes `<skills-dir>/<name>/SKILL.md`.

| Input | Skill keeps |
| --- | --- |
| MADR | Decision Outcome and its subsections |
| Nygard | Decision and Consequences; drops numeric title prefix |
| Y statement | Paragraph containing `we decided for` |
| Other Markdown | Whole body as fallback; review by hand |

Status comes from YAML header, Status heading, or leading body metadata. Superseded, rejected and deprecated skipped. Quoted values and letter case handled. Draft or missing status included. Review source decisions before use.

Name uses ASCII title slug, then filename, then `adr`, capped at 64 chars. Duplicate names fail before writes. Source files stay untouched.

### Group by tag

Front matter `tags` groups ADRs. Each tag becomes one skill named after tag slug; members appear as `#` sections in filename order. ADR without tags keeps own skill.

```yaml
---
status: accepted
tags: [kafka, messaging]   # or `tags: kafka, messaging`, or `- kafka` list
---
```

ADR with two tags lands in both skills. Tag matching untagged ADR's name fails before writes. Group metadata lists every member file and hash, comma separated; tagged ADR filename with comma fails before writes. YAML ` #` comments after tags ignored. Any member change marks group `stale`; all members retired removes group. Description lists member titles, capped at 1024 chars. Big groups dilute routing; prefer narrow tags.

## GitHub ADRs

CLI takes local folders. Clone source first. Replace placeholders with repo, reviewed commit SHA and actual ADR subfolder:

```bash
git clone https://github.com/YOUR_ORG/YOUR_ADR_REPO.git adr-source
git -C adr-source checkout REVIEWED_COMMIT_SHA
adr2skill build adr-source/docs/adr /path/to/project/.claude/skills
adr2skill check adr-source/docs/adr /path/to/project/.claude/skills
```

Private repo needs Git read access. Record source URL and commit in your project; skill metadata stores filename and hash only. Review source terms before sharing output.

For upstream changes, keep same checkout path:

```bash
git -C adr-source fetch origin
git -C adr-source checkout NEXT_REVIEWED_COMMIT_SHA
adr2skill check adr-source/docs/adr /path/to/project/.claude/skills
```

Check exits 1 on drift. Review ADR diff, then repeat `build`. Run rebuild separately from expected failing check, since `&&` stops on exit 1. CLI does not fetch or watch upstream.

## Source check and safe rebuild

`check` writes nothing. Exit 0 prints `Skills current.` Exit 1 means drift or error; usage errors exit 2.

| Row | Meaning |
| --- | --- |
| `missing` | Expected skill absent |
| `stale` | Source bytes or generated output changed |
| `retired` | Intact owned skill has no active ADR |
| `edited` | Expected output changed or belongs to other source; also tracks edited retired output while marker remains |

Build replaces only intact output owned by same source identity. Removes intact retired skills; preserves unrelated files. Hand edits cause clash at expected path. Edit ADR and rebuild instead. Direct output root, skill folder and skill file links refused. Keep output tree stable during build.

Each built skill has custom metadata:

```yaml
metadata:
  adr2skill-source: "0001-database.md"
  adr2skill-source-hash: "fnv1a64:<16 hex chars>"
  adr2skill-generator: "0.1.0"
```

Filename relative to input folder. Any source byte change asks rebuild, even dropped history. FNV hash detects accidental drift, provides no security proof. Fields belong to adr2skill, not universal provenance standard.

Default ownership tied to canonical source folder. For CI or moved checkouts, use same stable name on every build and check:

```bash
adr2skill build /path/to/adrs .apm/skills --source team/architecture
adr2skill check /path/to/adrs .apm/skills --source team/architecture
```

Choose unique name per source set; do not include commit SHA or local path. Name keeps output ownership portable; it does not fetch source or pin source revision. Record reviewed source and generator commits in sync tooling. Blank names fail. Output made without `--source` needs manual move-aside before switching to named ownership. Same applies to older unmarked output. Missing or changed marker can prevent tracking retired files. Check sees local source only.

## GitHub Action

After source and target checkouts, one step builds generator and updates skills:

```yaml
- uses: GauravRatnawat/adr2skill@FULL_REVIEWED_COMMIT_SHA
  with:
    source-directory: adr-source/adr
    skills-directory: .apm/skills
    source-id: team/architecture
```

Action sets up Rust, builds locked generator, then runs build and check. No model or APM needed. Changes stay in runner workspace; caller handles PR or artifact upload.

Separate ADR and skills repos: skills repo pulls. [Sync workflow](examples/github/sync-skills.yml) runs on schedule, manual run or `repository_dispatch` from ADR repo, checks out ADRs read-only, rebuilds skills and opens one PR with ADR commit in body. Write access stays in skills repo.

Private GitHub action access must allow caller repo. Private action under different owner may require authenticated checkout followed by `uses: ./adr2skill`; action cannot use input token to grant access to its own download. Keep repo private until sharing policy chosen.

## Use in agent-control with APM

Generic example: project named `agent-control`, proposed package `engineering`. Follow your project's own authoring, licence and release rules.

```bash
cd /path/to/agent-control
adr2skill build /path/to/adrs packages/engineering/.apm/skills
adr2skill check /path/to/adrs packages/engineering/.apm/skills
```

Create `packages/engineering/apm.yml` if package new:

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

Replace example licence and version with project values. Generated ADR metadata does not replace project provenance rules. Review output, generate package lock with APM, run project checks, then submit through normal PR flow:

```bash
cd packages/engineering
apm install --target claude,codex
```

Commit generated skills, manifest and APM lockfile together. Include source ADRs if stored in same repo. Hand adapted skills need manual merge on later rebuild. Keep marketplace output under existing release tooling.

Consumer adds source package under existing manifest's `dependencies.apm`:

```yaml
dependencies:
  apm:
    - /absolute/path/to/agent-control/packages/engineering
```

Run `apm install --target claude,codex` from consumer project. APM installs skills; adr2skill checks source freshness in source checkout. For frozen install, audit and shared Git package use, see [APM sample](examples/apm/README.md).

## Eval

```bash
cargo run -- build examples/adr target/example-skills
cargo run -- eval target/example-skills examples/cases.txt \
  --ask "sh examples/ask-claude.sh"
```

Cases use `skill-name: task` or `none: task`. Model gets names, descriptions and task on stdin; must emit one known name or `none`. Surrounding quotes or backticks accepted. Invalid input fails before calls. Exit 0 means all cases pass; misses, bad replies and model errors exit 1.

Default command `claude -p`. Wrapper above disables tools and external MCP config. Model login needed; calls can cost money. `--ask` supports shell quoting, escaped spaces and empty args, with no shell expansion. Example: `--ask "'/path with spaces/model' --label 'two words'"`. Caller must bound model runtime for unattended use.

Eval measures one routing choice per task, not policy compliance. [Live results](validation/results.md): same 12 synthetic cases passed twice; two agent smoke cases checked relevant load and unrelated skip. [APM results](validation/apm.md) record install and integrity checks.

## Develop

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

Tests need no model login. Live eval opt in. Coverage percent unmeasured.

## License

MIT. Sample ADRs synthetic.
