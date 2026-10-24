#!/usr/bin/env bash
set -euo pipefail

binary="${ADR2SKILL_BINARY:?Need generator binary}"
source_dir="${ADR2SKILL_SOURCE_DIR:?Need ADR folder}"
skills_dir="${ADR2SKILL_SKILLS_DIR:?Need skills folder}"
source_id="${ADR2SKILL_SOURCE_ID:?Need stable source name}"

"$binary" build "$source_dir" "$skills_dir" --source "$source_id"
"$binary" check "$source_dir" "$skills_dir" --source "$source_id"
