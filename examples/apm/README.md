# Optional APM sample

Needs Rust and Microsoft APM. Tested APM 0.30.0.

From this folder:

```bash
apm run build
apm run check
```

Build reads `../adr`, writes three skills under `.apm/skills`. Check writes nothing. Manifest uses `includes: auto` to ship skills.

In separate consumer project's `apm.yml`:

```yaml
name: my-project
version: 0.1.0
dependencies:
  apm:
    - /absolute/path/to/adr2skill/examples/apm
```

Run from consumer:

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
apm audit --ci --no-policy
```

Commit consumer manifest and generated lock together. `--no-policy` keeps this smoke focused on integrity; normal audit can use org policy. Skills land in `.claude/skills` and shared `.agents/skills`, metadata intact.

For team use, commit built `.apm/skills` in source package. Replace local dependency with reviewed Git pin such as `owner/repo/path#<full-commit-sha>`. Review updates through `apm update`, then install and audit. Run ADR check and rebuild in source checkout before updating consumers.

Demo ignores generated skills and install state. Installing demo from Git without building it first supplies no skills. No package published here.

Optional `apm pack --offline` creates plugin bundle. APM 0.30.0 local-only bundle lacked embedded lockfile despite success message; install skipped integrity check. Prefer manifest flow above. [Recorded proof](../../validation/apm.md) keeps bundle test details.
