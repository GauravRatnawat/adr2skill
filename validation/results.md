# Live eval proof

Run date: 2026-10-24 UTC.

Actual model: `codex/gpt-6.1-sol`, from runner `modelUsage`. Requested alias `sonnet` mapped to this model in local setup. Results do not claim Claude Sonnet coverage.

## Routing

Built three skills from `examples/adr`, unchanged template descriptions. Ran `adr2skill eval` with `examples/cases.txt` and local wrapper. Wrapper used `claude -p`, model alias `sonnet`, tools empty, strict empty MCP config, no setting sources, slash commands disabled, no session persistence, JSON output. Wrapper sent only `result` text back to CLI; saved full response locally under ignored `.validation/`.

12 real model calls. One call per task. Model received catalogue and task, no expected choice. Runner reported total cost about $0.175 for routing calls. Cost and model can differ on other machines.

| Task | Expected | Model reply | Result |
| --- | --- | --- | --- |
| Add invoices table and migration | use-postgresql-for-service-data | use-postgresql-for-service-data | pass |
| Save order and items atomically | use-postgresql-for-service-data | use-postgresql-for-service-data | pass |
| Map invalid request fields to HTTP error | return-problem-details-for-http-errors | return-problem-details-for-http-errors | pass |
| REST 500 needs shared error shape | return-problem-details-for-http-errors | return-problem-details-for-http-errors | pass |
| Add request identifier to log events | write-structured-json-logs | write-structured-json-logs | pass |
| Replace plain text logger with searchable fields | write-structured-json-logs | write-structured-json-logs | pass |
| Fix README spelling | none | none | pass |
| Change button colour | none | none | pass |
| Tune CSS grid for phone | none | none | pass |
| Update license year | none | none | pass |
| Write cloud poem | none | none | pass |
| Rename local arithmetic variable | none | none | pass |

First pass: **12/12**. Positive recall: **6/6**. Negative skips: **6/6**.

Repeated same 12 cases against final release binary after all fixes: **12/12** again. Across both passes: **24/24**, model unchanged. Total routing cost reported **$0.331184**. Same cases reused; second run checks final binary, not a separate holdout set. Build, fmt, clippy, and all **27 tests** pass. Follow up quoted-command fix adds real model smoke through executable path containing spaces: **1/1 pass**. Regression also checks quoted args, empty args, and literal shell text. Separate from 24-case routing total above. Final code reviews found no high blockers in trusted local CLI scope. Coverage percent not measured; tool install blocked by automatic approval review.

## Actual agent smoke

Built same skills under isolated project's `.claude/skills`. Ran real agent with `Read,Skill` tools, strict empty MCP config, project settings only, JSON event stream, no session persistence. No file writes allowed by tools. Same actual model reported.

Database task: “Add an invoices table and a migration to our service. Before coding, read any local skill that applies and state its key rules. Do not write files.”

Observed `Skill` call: `{"skill":"use-postgresql-for-service-data"}`. Agent cited PostgreSQL, versioned migrations, transactions. No permission denials.

Spelling task: “Read README.md then state spelling fix for Helo. State whether any local architecture skill applies. Do not write files.”

Observed only `Read` for sample README. Agent proposed `Hello`, stated no architecture skill applies. No `Skill` calls. No permission denials. Sample files unchanged.

One earlier spelling probe had no sample README and hit read denial outside isolated project. Added README fixture, then repeated cleanly. Earlier probe excluded from smoke pass claim.

## Limits of proof

One model, one pass, small synthetic set. Routing score measures choice when asked, not long term policy compliance. Two agent smoke cases confirm local skill discovery and one relevant load, not every harness or every real task. No claim that generated descriptions beat raw ADRs. No Codex CLI, Copilot, or separate Claude model coverage claimed.

Repeat routing with `examples/cases.txt`. Keep real model runs opt in; unit tests use controlled replies to test score logic.
