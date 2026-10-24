# adr2skill

Your team write decisions down. Now your AI agents follow them.

`adr2skill` turn architecture decision records (ADRs) into [Agent Skills](https://agentskills.io) (`SKILL.md`) that Claude Code and Codex load when work touch that decision.

## Status

v0.1 in progress. First target: MADR format, superseded ADRs skipped.

## Plan

1. `build`: ADR folder in, skills folder out. Keep Decision + rules only. Write task shaped `description`.
2. `eval`: should fire / should not fire prompts per skill, hit rate per tool. Opt in, need API key.
3. `adr-reviewer` agent: check diff against ADRs, cite ADR number per finding.

## Develop

```bash
uv run python -m unittest discover -s tests -t .
```

## License

MIT
