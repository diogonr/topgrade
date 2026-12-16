#!/usr/bin/env bash
# Assemble the release in the Git index. Never execute upstream code in the publishing job.
set -euo pipefail

source_sha=${1:?expected upstream commit}
base=$(cat .github/fork/upstream)
[[ $source_sha =~ ^[0-9a-f]{40}$ && $base =~ ^[0-9a-f]{40}$ ]]
git fetch --quiet --no-tags https://github.com/topgrade-rs/topgrade.git "$source_sha"
git merge-base --is-ancestor "$base" "$source_sha" || {
  echo "Upstream history diverged from $base. Review the release manually." >&2
  exit 1
}

# The difference from the previous release is the patch. Keep the fork's
# automation local and let Git reconcile upstream changes to renamed files.
git read-tree "$source_sha"
git restore --staged --source=HEAD -- .github
git diff --binary "$base" HEAD -- . ':!.github' | git apply --cached --3way
blob=$(printf '%s\n' "$source_sha" | git hash-object -w --stdin)
git update-index --add --cacheinfo "100644,$blob,.github/fork/upstream"
git write-tree
