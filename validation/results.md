# Live eval results

## Claude Sonnet 5.5 routing (2026-11-28)

`examples/ask-claude.sh` now passes the full model ID `claude-sonnet-5-5` instead of the `sonnet` alias, because an alias can be remapped to another model. A probe call with `--output-format json` reported `modelUsage` for `claude-sonnet-5-5` only.

Same skills from `examples/adr`, same 12 cases in `examples/cases.txt`:

| Run | Should load | Should skip | Total |
| --- | --- | --- | --- |
| First run | 6/6 | 6/6 | 12/12 |
| Repeat | 6/6 | 6/6 | 12/12 |

Still no holdout set, no tag-grouped skills, and no agent smoke test with this model.

## Earlier run (2026-10-24)

Run on 2026-10-24 (UTC). The `sonnet` alias resolved to the model `codex/gpt-6.1-sol` on this machine, so these results say nothing about Claude Sonnet itself.

## Routing

We built three skills from `examples/adr` and ran the 12 cases in `examples/cases.txt`: six tasks where a skill should load and six where none should. The model saw the skill list and the task, but not the expected answer. It ran through `examples/ask-claude.sh` with tools, MCP servers, settings, slash commands and session history all turned off.

| Run | Should load | Should skip | Total |
| --- | --- | --- | --- |
| First run | 6/6 | 6/6 | 12/12 |
| Repeat with release build | 6/6 | 6/6 | 12/12 |

Both runs used the same cases; there was no separate holdout set. Routing calls cost $0.33 in total. One more call, through a model command path containing spaces, also passed.

## Agent smoke test

A test project had the built skills in `.claude/skills`. The agent could only use the `Read` and `Skill` tools, could not write files, and had no MCP servers.

| Task | What happened |
| --- | --- |
| Plan an invoices table and migration, reading any relevant rules | Loaded `use-postgresql-for-service-data` and followed it: PostgreSQL, versioned migrations, transactions |
| Read the README and fix the typo `Helo` | Only read the file, proposed `Hello`, loaded no skill |

Neither run hit a permission denial, and the sample files stayed unchanged. An earlier typo test had no README to read, so it was dropped and run again with one.

## Limits

- One model and a small, made-up case set.
- Routing shows which skill the agent picks, not whether it follows the decision over time.
- The smoke test covers one load and one skip, not every agent or task.
- No comparison with giving the agent the raw ADRs.
- No runs with the Codex CLI or Copilot. Claude Sonnet 5.5 routing is covered above.
- Source metadata and tag grouping were added after these runs.

To repeat, use the `eval` command in the [README](../README.md#check-that-agents-pick-the-right-skill). Model calls are opt-in.
