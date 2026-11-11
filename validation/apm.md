# APM validation

Run on 2026-10-24 with Microsoft APM 0.30.0, using only the made-up sample ADRs.

## What we ran

In the package folder, `apm run build` made three skills and `apm run check` printed `Skills current.`

In a separate test project that depended on the package by local path:

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
apm audit --ci --no-policy
```

## Results

- All three commands passed. The audit passed 10 checks and found no drift.
- A bundle made with `apm pack --offline` also installed three skills for both Claude and Codex.
- All 12 installed copies, across both install routes, matched the generated files byte for byte, metadata included.

## Problems found

- The `apm pack` bundle had no lockfile, even though APM reported success. Installing it warned that the integrity check was skipped.
- Installing the bundle from a relative path with `--root` failed. An absolute path worked.
- The manifest install created a lockfile and passed both the frozen install and the audit.

## Not covered

- Organisation policy checks. The policy repo was not available, so policy discovery was turned off.
- Updating or publishing a remote package.
- Whether agents pick the right skill. See [routing results](results.md) for that.
