#!/usr/bin/env bash
set -euo pipefail

binary="${ADR2SKILL_BINARY:?Need generator binary}"
source_dir="${ADR2SKILL_SOURCE_DIR:?Need ADR folder}"
if [[ -n "${ADR2SKILL_ADAPTER:-}" ]]; then
    repo="${ADR2SKILL_REPO_DIR:?Need target repo}"
    revision="${ADR2SKILL_REVISION:?Need generator revision}"
    python3 "$ADR2SKILL_ADAPTER" --upstream "$source_dir" --repo "$repo" \
        --generator "$binary" --generator-revision "$revision"
    python3 "$ADR2SKILL_ADAPTER" --upstream "$source_dir" --repo "$repo" \
        --generator "$binary" --generator-revision "$revision" --check
    (cd "$repo" && apm run check)
else
    skills_dir="${ADR2SKILL_SKILLS_DIR:?Need skills folder}"
    source_id="${ADR2SKILL_SOURCE_ID:?Need stable source name}"
    "$binary" build "$source_dir" "$skills_dir" --source "$source_id"
    "$binary" check "$source_dir" "$skills_dir" --source "$source_id"
fi
