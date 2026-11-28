# adr2skill

Turn your architecture decision records (ADRs) into skills that coding agents such as Claude Code and Codex can load.

You keep writing ADRs as usual. adr2skill reads them, keeps only the decision, and writes one `SKILL.md` per decision or per tag. A GitHub Action keeps a shared skills repo in sync with your ADR repo.

## Contents

- [Install](#install)
- [Quick start](#quick-start)
- [How ADRs become skills](#how-adrs-become-skills)
- [Group ADRs by tag](#group-adrs-by-tag)
- [Keep skills up to date](#keep-skills-up-to-date)
- [GitHub Action](#github-action)
- [Check that agents pick the right skill](#check-that-agents-pick-the-right-skill)
- [Development](#development)

## Install

You need Rust.

```bash
cargo install --git https://github.com/GauravRatnawat/adr2skill
```

Or, from a local clone:

```bash
cargo install --path .
```

## Quick start

From the project where your agent works:

```bash
adr2skill build path/to/adrs .claude/skills
adr2skill check path/to/adrs .claude/skills
```

Claude Code reads skills from `.claude/skills`. Codex reads them from `.agents/skills`. Start a new agent session after building so it picks up the new skills.

## How ADRs become skills

adr2skill reads the `*.md` files directly inside the folder you give it. It does not look in subfolders, so keep your index, README and templates somewhere else.

It keeps only the part of each ADR an agent needs:

| ADR format | What the skill keeps |
| --- | --- |
| MADR | The "Decision Outcome" section and its subsections |
| Nygard | The "Decision" and "Consequences" sections |
| Y-statement | The paragraph containing "we decided for" |
| Anything else | The whole body. Review these by hand. |

**Status.** adr2skill reads the status from YAML front matter, a "Status" section, a `Status:` line at the top of the body, or a `| Status | ... |` row in a header table above the first `##` heading. In a table row that lists every option, the **bold** one counts: `Draft \| **Accepted** \| Superseded` means accepted. ADRs that are superseded, rejected or deprecated are skipped. Drafts and ADRs with no status are included.

**Names.** The skill name comes from the ADR title, turned into lowercase words joined by dashes (max 64 characters). Numbered titles like `2. Use PostgreSQL` or `ADR-0002: Use PostgreSQL` drop the number. Long names are cut at the last whole word. If the title gives nothing usable, the filename is used. Two ADRs that end up with the same name stop the build before anything is written.

Your ADR files are never changed.

## Group ADRs by tag

Add `tags` to an ADR's front matter to group related decisions into one skill:

```yaml
---
status: accepted
tags: [kafka, messaging]
---
```

`tags: kafka, messaging` and a YAML list (`- kafka`) also work. Comments after a `#` are ignored.

ADRs without front matter can use a `Topic` row in the header table instead:

```markdown
| Status | **Accepted** |
| Tags   | process, guideline |
| Topic  | git-process |
```

Only `Topic` groups. A `Tags` row in the table is left alone, because teams often use it for broad categories such as `guideline`, and grouping on those makes one huge skill.

How grouping works:

- Each tag becomes one skill named after the tag, for example `kafka`.
- Inside it, each ADR becomes a `#` section, in filename order.
- An ADR with two tags appears in both skills.
- ADRs without tags still get their own skill.
- The build fails if a tag has the same name as an untagged ADR's skill.
- The build fails if a tagged ADR's filename contains a comma.

Keep tags narrow. A skill that covers too many topics gets a vague description, and agents are less likely to pick it at the right time.

## Keep skills up to date

`check` compares your ADRs with the built skills. It never writes anything.

| Exit code | Meaning |
| --- | --- |
| 0 | Skills are current. Prints `Skills current.` |
| 1 | Something has drifted, or an error happened |
| 2 | Wrong command usage |

Each drift line starts with one of these words:

| Word | Meaning |
| --- | --- |
| `missing` | A skill that should exist is not there |
| `stale` | The ADR changed since the skill was built. For a group, any member ADR changed. |
| `retired` | A skill still exists but its ADR is no longer active |
| `edited` | Someone changed the skill by hand, or it belongs to another source |

To fix drift, review the ADR changes and run `build` again. Do not chain `check && build`: `check` exits 1 on drift, so `build` would never run.

**What build will touch.** `build` only replaces or removes skills it created itself for the same source. Other files in the folder are left alone. If you edit a generated skill by hand, the next build refuses to overwrite it. Change the ADR instead. Symlinks in the output folder are refused.

**Metadata.** Every skill records where it came from:

```yaml
metadata:
  adr2skill-source: "0001-database.md"
  adr2skill-source-hash: "fnv1a64:<16 hex chars>"
  adr2skill-generator: "0.1.0"
```

For a group, both fields list every member, separated by commas. The hash detects accidental changes. It is not a security check.

**Stable source name.** By default, build output belongs to the ADR folder's full path. In CI the checkout path can change between runs, so give the source a fixed name and use it for every build and check:

```bash
adr2skill build path/to/adrs .apm/skills --source team/architecture
adr2skill check path/to/adrs .apm/skills --source team/architecture
```

Pick one unique name per ADR set. Do not put a commit SHA or local path in it. Skills built without `--source` must be moved aside by hand before you switch to a named source.

## GitHub Action

The action builds adr2skill and runs `build` then `check` in one step. It needs no model and no extra tools.

```yaml
- uses: GauravRatnawat/adr2skill@<full commit SHA>
  with:
    source-directory: adr-source/adr   # folder with your ADRs
    skills-directory: skills           # where skills go (default: .apm/skills)
    source-id: team/architecture       # stable source name (default: architecture-decisions)
```

The action only changes files on the runner. Your workflow decides what to do with them, such as opening a pull request.

### Separate ADR and skills repos

If your ADRs and your shared skills live in different repos, let the skills repo pull from the ADR repo. Copy [`examples/github/sync-skills.yml`](examples/github/sync-skills.yml) into the skills repo. It:

1. Runs every Monday, on demand, or when the ADR repo sends a `repository_dispatch` event of type `adr-changed`.
2. Checks out the ADR repo with a read-only token.
3. Runs this action.
4. Opens one pull request that names the ADR commit it was built from.

Only the skills repo needs write access. Replace every placeholder in the file before using it.

**Private repos.** If adr2skill is private, its access settings must allow the calling repo. If it belongs to a different owner, check it out with a token and use `uses: ./adr2skill` instead.

### Using APM

To package the skills with [Microsoft APM](https://github.com/microsoft/apm), see the [APM example](examples/apm/README.md).

## Check that agents pick the right skill

`eval` asks a model which skill it would load for each task in a list, and reports the misses.

```bash
cargo run -- build examples/adr target/example-skills
cargo run -- eval target/example-skills examples/cases.txt --ask "sh examples/ask-claude.sh"
```

Each line in the cases file is `skill-name: task`, or `none: task` when no skill should load. The model sees only skill names, descriptions and the task, and must answer with one skill name or `none`. Exit code 0 means every case passed.

The default model command is `claude -p`. The example script [`examples/ask-claude.sh`](examples/ask-claude.sh) turns off tools and MCP servers. Model calls need a login and may cost money.

`eval` checks that the agent picks the right skill. It does not check that the agent follows the decision. Recorded runs: [routing results](validation/results.md), [APM results](validation/apm.md).

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Tests need no model login. CI runs the same checks and runs the action on the sample ADRs.

## License

MIT. The sample ADRs are made up.
