# adr2skill

Your team write decisions down. Now your AI agents follow them.

`adr2skill` turn architecture decision records (ADRs) into [Agent Skills](https://agentskills.io) (`SKILL.md`) that Claude Code and Codex load when work touch that decision.

## Install

```bash
cargo install --git https://github.com/GauravRatnawat/adr2skill
```

## Use

```bash
# Claude Code, this repo only
adr2skill build docs/decisions .claude/skills

# Codex, every repo on this machine
adr2skill build docs/decisions ~/.agents/skills
```

Each active ADR becomes `<skills-dir>/<slug-of-title>/SKILL.md`. Output print one skill name per line.

What it keep and drop:

| ADR part | In skill? |
| --- | --- |
| `# Title` | yes, as `name` (slug) and in `description` |
| `## Decision Outcome` and its `###` subsections | yes, the body |
| Context, Considered Options, Pros and Cons, More Information | no, history not needed at coding time |
| `status: superseded`, `rejected`, `deprecated` | whole ADR skipped |

## Status

v0.1. Supports [MADR](https://adr.github.io/madr/) with YAML frontmatter `status`. Description is a template for now. `eval` will measure if it fire.

## Plan

1. `build`: ADR folder in, skills folder out. Keep Decision + rules only. Write task shaped `description`.
2. `eval`: should fire / should not fire prompts per skill, hit rate per tool. Opt in, need API key.
3. `adr-reviewer` agent: check diff against ADRs, cite ADR number per finding.

## Develop

```bash
cargo test
```

## License

MIT
