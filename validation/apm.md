# Source and APM proof

Run date: 2026-10-24. Microsoft APM 0.30.0. Synthetic sample ADRs only.

Source tests: metadata records relative filename, FNV source hash, crate version. CLI test walks absent output, fresh build, changed source, rebuild, retired ADR, deleted ADR. Check leaves output bytes intact. More tests cover edited retired output and direct root/folder/file links. Each new behavior test failed before implementation, then passed.

From `examples/apm`:

```bash
apm run build
apm run check
apm pack --offline
```

Build made three skills. Check printed `Skills current.` Pack made plugin bundle. Absolute bundle path installed into isolated consumer for `claude,codex`. Relative bundle path with `--root` failed path lookup; absolute path worked.

Second isolated consumer used `dependencies.apm` with local source package path. Ran:

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
apm audit --ci --no-policy
```

Install and frozen install passed. Audit passed all 10 checks, drift none. Both routes deployed three skills to `.claude/skills` and `.agents/skills`. Compared all 12 installed `SKILL.md` copies with generated source bytes. All match, custom ADR metadata preserved.

APM 0.30.0 default plugin pack claimed embedded lockfile but emitted none for local-only sample, even after source install. Bundle install warned integrity check skipped. Manifest dependency flow did generate consumer lockfile and pass frozen install plus audit. Do not treat bundle smoke as locked install proof.

APM install warned org policy repo unavailable. No policy compliance claimed. Audit here tests local integrity with policy discovery disabled. No remote package, registry publication, or remote update tested.

Full Rust suite now 31 tests. Build, check, fmt and clippy pass. Coverage percent unmeasured because coverage tool install blocked earlier. Earlier real routing proof in `results.md` predates source metadata; no new model routing claim from these offline checks.
