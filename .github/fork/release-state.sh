#!/usr/bin/env bash
# Run again with the publishing token, which can also see unpublished drafts.
set -euo pipefail

tag=${1:?expected fork tag}
sha=${2:?expected upstream commit}
[[ $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+-stickler\.[1-9][0-9]*$ ]]

# A successful empty listing means no release. Transport and API errors must fail.
draft=$(gh api --paginate "repos/$GITHUB_REPOSITORY/releases?per_page=100" \
  --jq ".[] | select(.tag_name == \"$tag\") | .draft")
ref="refs/tags/$tag"
case "$draft" in
  false)
    if [[ $(git show "$ref:.github/fork/upstream") != "$sha" ]]; then
      echo "Published $tag is missing its tag or points to a different upstream commit." >&2
      exit 1
    fi
    echo published
    ;;
  '')
    # A previous atomic push can have succeeded before release creation failed.
    # Only retry that exact commit. Never move a tag already used by Cargo.
    if git show-ref --verify --quiet "$ref" &&
       [[ $(git rev-parse "$ref") != "$GITHUB_SHA" || $(git show "$ref:.github/fork/upstream") != "$sha" ]]; then
      echo "Unpublished $tag conflicts with this build. Check the tag and .github/fork/revision." >&2
      exit 1
    fi
    echo pending
    ;;
  *)
    echo "An unfinished or ambiguous release exists for $tag. Review its draft before retrying." >&2
    exit 1
    ;;
esac
