# Source check and optional APM plan

**Goal:** Track ADR source per skill. Check local drift without writes. Ship optional APM sample.

**Architecture:** Build and check share ADR scan and rendered skill text. Keep current ownership marker for safe rebuilds. APM package holds generated skills under `.apm/skills`; standalone Rust CLI needs no APM.

**Tech stack:** Rust stdlib, existing shlex, Microsoft APM 0.30.0.

**Spec:** User chose optional APM. Rust CLI owns local ADR freshness. APM owns package install, pins, lockfile, updates. Repo stays private.

## Constraints

No network in build or check. No silent overwrite of hand edits. One failing test per RED commit, minimal GREEN commit next. Existing authorization covers continued RED to GREEN work. Source metadata custom, not APM standard. FNV hash detects accidental drift, not hostile changes. Any source byte change needs rebuild, even history change. No claim that source change means decision changed.

## Review focus

Missing output must fail with no folder created. Hand edits must fail and stay intact. Retired source must flag owned stale output. Unrelated skills must stay outside source cleanup. Symlinks must not hide stale output. APM install must preserve source metadata.

## Task 1: Source metadata

Files: `src/lib.rs`, `tests/build.rs`.

Interface: `build_dir(&Path, &Path) -> io::Result<Vec<String>>` unchanged. Each built skill gains flat string metadata: `adr2skill-source`, `adr2skill-source-hash`, `adr2skill-generator`. Source is filename relative to input folder. Hash is `fnv1a64:<16 hex>`. Generator is crate version. Plain `to_skill` stays unchanged.

1. Write one test `built_skill_tracks_source_bytes_and_generator`. Assert filename, known source hash, crate version, changed hash after source edit.
2. Run `cargo test`; expect one assertion failure from missing metadata. Verify and commit RED.
3. Add metadata before ownership checksum. Run full suite. Verify and commit GREEN.

## Task 2: Read-only check

Files: `src/lib.rs`, `src/check.rs`, `src/main.rs`, `tests/check.rs`.

Interface: `check_dir(&Path, &Path) -> io::Result<Vec<String>>`. Empty list means current. Rows `missing <name>`, `stale <name>`, `retired <name>`, `edited <name>`. CLI `check <adr-dir> <skills-dir>` prints rows and exits 1 when drift, prints `Skills current.` and exits 0 when clean. Input and output errors exit 1. Usage errors exit 2.

1. Write one CLI lifecycle test `check_reports_source_drift_without_writes`. Fresh build clean; changed source stale; rebuilt clean; absent output missing; retired source retired. Snapshot output bytes around each check. Missing output stays absent.
2. Run suite; expect usage exit mismatch. Verify and commit RED.
3. Extract shared source preparation from builder. Compare expected generated body, independent of ownership footer. Check owned extra output. Implement CLI. Run suite. Verify and commit GREEN.

## Task 3: Edited and linked output

Files: `src/check.rs`, `tests/check.rs`, `src/lib.rs` if ownership helper needed.

1. Write one test `check_flags_edited_retired_output`. Retire ADR after editing generated file. Check must fail with edited row, preserve bytes, ignore unrelated file. Verify and commit RED.
2. Add same-source marker recognition separate from intact checksum. Run suite. Verify and commit GREEN.
3. Write one Unix test `check_refuses_linked_output`. Root, active skill folder, and skill file links fail and preserve target. Retired folder links fail conservatively. Verify and commit RED.
4. Refuse direct links during check. Run suite. Verify and commit GREEN.

## Task 4: Optional APM sample

Files: `examples/apm/apm.yml`, `examples/apm/README.md`, `examples/apm/.gitignore`, root `README.md`.

Use `includes: auto`, empty dependencies, scripts for build and check. Source is `../adr`; output `.apm/skills`. Use `cargo run --manifest-path ../../Cargo.toml -- ...` so scripts need no installed binary. Ignore generated skills, package build, local lock and install state in sample. Keep APM optional.

Run actual `apm run build`, `apm run check`, `apm pack --offline`, then install packed bundle into isolated consumer with `--target claude,codex`. Confirm three skills plus metadata preserved. Let APM generate lockfile; never hand edit it. Explain source freshness separate from APM lock integrity. Record exact tested version and commands. Commit sample and docs.

## Progress

Task 1 complete: `9cc5b18` RED, `133e73e` GREEN. Source metadata regression pass.

Task 2 complete: `73ee6d7` RED, `854cc2f` GREEN. Check lifecycle regression pass.

Task 3 complete: `02bed40` RED, `1a6f1f5` GREEN for edits. `d58f4e3` RED, `959f91c` GREEN for links. All 31 tests pass.

Task 4 complete: `8b51354`. Real APM sample build/check/pack, isolated bundle install, manifest install, frozen install, audit pass. See `validation/apm.md`.

Ruling: check flags any source byte drift, including dropped history. Source hash then stays exact; cost is extra rebuild for prose-only edits.

Ruling: keep canonical-folder ownership to preserve current safe overwrite rules. Source metadata portable, ownership local. Cost is manual move-aside when rebuilding copied output in new checkout.

Ruling: use tested manifest dependency flow for locked installs. APM 0.30.0 local-only plugin bundle lacked embedded lock despite success message. Bundle route stays documented with warning, not claimed as locked.

## Final gate

Run build, cargo check, fmt, clippy, full tests, diff check. Coverage remains unmeasured because tool install was blocked earlier. Fresh reviewer checks changes since `dd761af`, especially source drift, edits, links, APM install. Fix important findings through RED then GREEN. Push existing private feature branch. No merge or visibility change.
