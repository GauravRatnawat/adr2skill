# Optional APM sample

Needs Rust and Microsoft APM. Tested APM 0.30.0. Standalone CLI still works without APM.

From this folder:

```bash
apm run build
apm run check
apm pack --offline
```

Build reads `../adr`. Writes three skills under `.apm/skills`. Check compares current source bytes and generated content, writes nothing. Pack includes local skills through `includes: auto`.

To test package install in separate project, put source package path in that project's `apm.yml`:

```yaml
name: my-project
version: 0.1.0
dependencies:
  apm:
    - /absolute/path/to/adr2skill/examples/apm
```

Then run from consumer project:

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
apm audit --ci --no-policy
```

APM writes `apm.lock.yaml`. Commit consumer manifest and lock together. Normal audit can also use org policy; `--no-policy` here keeps sample focused on package integrity. Local source path suits dev use. Shared repo should commit built `.apm/skills` and use Git source pinned to reviewed commit, like `owner/repo/path#<full-commit-sha>`. APM updates that dependency through `apm update`, then `apm install` and `apm audit`.

For packed bundle install:

```bash
apm install /absolute/path/to/adr2skill/examples/apm/build/adr2skill-example-0.1.0 \
  --root /absolute/path/to/consumer --target claude,codex
```

APM 0.30.0 resolves relative bundle path from destination when `--root` set. Use absolute path. Its default plugin pack reported embedded lockfile but emitted none for this local-only package. Bundle install worked, with warning that integrity check skipped. Use manifest dependency flow above for tested lockfile plus frozen install and audit.

APM installs skills to `.claude/skills` and shared `.agents/skills` for these targets. It preserves whole skill text, source metadata included. Consumer cannot rebuild source from metadata alone. Run `apm run check` in source package checkout after ADR edits, rebuild there, review and commit output, then update consumer dependency. APM lock tracks package state; custom ADR hash tracks source state.

Generated files and local install state ignored in this demo. Real source package must commit generated skills for remote consumers. No package published by this example.
