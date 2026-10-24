# Live eval results

2026-10-24 UTC. Actual model `codex/gpt-6.1-sol`, from runner `modelUsage`. Requested `sonnet` alias mapped to this model locally; no Claude Sonnet coverage claimed.

## Routing

Built three skills from `examples/adr`. Ran `examples/cases.txt`: six relevant tasks, six unrelated tasks. Model got catalogue and task, no expected choice. Wrapper used `claude -p`, tools empty, strict empty MCP config, no setting sources, no slash commands, no session persistence, JSON output. Only `result` returned to CLI. Raw responses saved locally under ignored `.validation/`.

| Run | Relevant choices | Unrelated skips | Total |
| --- | --- | --- | --- |
| First | 6/6 | 6/6 | 12/12 |
| Release binary repeat | 6/6 | 6/6 | 12/12 |

Same cases reused, no independent holdout. Total routing cost reported $0.331184. Extra real model call through executable path with spaces passed 1/1, separate from routing total. Model and costs can differ elsewhere.

## Agent smoke

Isolated project had generated `.claude/skills`. Agent used `Read,Skill` tools, strict empty MCP config, project settings only, no session persistence. Same actual model. No file writes allowed.

| Task | Observed |
| --- | --- |
| Plan invoices table and migration; read applicable rules | `Skill` invoked `use-postgresql-for-service-data`; cited PostgreSQL, versioned migrations, transactions |
| Read README and fix `Helo`; state applicable architecture skill | Only `Read`; proposed `Hello`, no skill loaded |

Both clean runs had no permission denials; sample files unchanged. Earlier spelling probe lacked README and hit outside read denial. Excluded, then repeated with fixture.

One model, small synthetic set. Routing measures asked choice, not long term compliance. Agent smoke proves one relevant load and one skip, not all harnesses or tasks. No comparison against raw ADRs; no separate Codex CLI, Copilot or Claude model coverage. Source metadata was added after these model runs.

Repeat with README eval command. Real model runs opt in.
