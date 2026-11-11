# APM example

This folder shows how to ship ADR skills as a [Microsoft APM](https://github.com/microsoft/apm) package. It is optional. You need Rust and APM (tested with 0.30.0).

## Build the package

From this folder:

```bash
apm run build
apm run check
```

`build` reads the sample ADRs in `../adr` and writes three skills to `.apm/skills`. `check` confirms they are current and writes nothing. `includes: auto` in `apm.yml` ships everything under `.apm/skills`.

## Install it in another project

Add the package to that project's `apm.yml`:

```yaml
name: my-project
version: 0.1.0
dependencies:
  apm:
    - /absolute/path/to/adr2skill/examples/apm
```

Then, from that project:

```bash
apm install --target claude,codex
apm install --frozen --target claude,codex
apm audit --ci --no-policy
```

Skills land in `.claude/skills` and `.agents/skills`. Commit `apm.yml` and the lockfile together. `--no-policy` skips your organisation's policy checks; drop it if you have a policy repo.

## Use it for a real team

1. Commit the built `.apm/skills` folder in the package. This demo ignores it, so installing the demo from Git gives you no skills.
2. In consumers, replace the local path with a pinned Git reference such as `owner/repo/path#<full commit SHA>`.
3. When ADRs change, run `check` and `build` in the package first, then `apm update`, `apm install` and `apm audit` in consumers.

## Known issue

`apm pack --offline` (APM 0.30.0) makes a bundle without a lockfile, even though it reports success. Installing that bundle skips the integrity check. Use the manifest flow above instead. Details are in the [validation notes](../../validation/apm.md).
