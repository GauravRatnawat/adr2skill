# APM validation

2026-10-24. Microsoft APM 0.30.0. Synthetic sample ADRs only.

`apm run build` made three skills. `apm run check` printed `Skills current.`

Isolated consumer used local package dependency, then ran:

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
apm audit --ci --no-policy
```

All pass. Audit passed 10 checks, no drift. Separate `apm pack --offline` bundle install also deployed three skills for Claude and Codex. All 12 installed copies across both routes matched generated source bytes, metadata intact.

APM 0.30.0 plugin pack emitted no embedded lockfile for local-only sample despite success message. Bundle install warned integrity check skipped. Relative bundle path with `--root` failed lookup; absolute path worked. Manifest flow generated lock and passed frozen install plus audit.

Org policy repo unavailable during install. Audit disabled policy discovery; no policy compliance claimed. No remote package update or publication tested. These offline checks add no model routing proof.
