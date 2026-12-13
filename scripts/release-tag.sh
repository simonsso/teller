#!/usr/bin/env bash
set -euo pipefail

dry_run=false
case "${1:-}" in
  "")
    ;;
  --dry-run)
    dry_run=true
    ;;
  *)
    echo "Usage: bash scripts/release-tag.sh [--dry-run]" >&2
    exit 2
    ;;
esac

branch=$(git branch --show-current)
if [[ "$branch" != "master" ]]; then
  echo "Release tags must be created from master (currently on $branch)" >&2
  exit 1
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Working tree must be clean before creating a release tag" >&2
  exit 1
fi

git fetch origin master --tags
if [[ "$(git rev-parse HEAD)" != "$(git rev-parse refs/remotes/origin/master)" ]]; then
  echo "Local master must match origin/master before tagging a release" >&2
  exit 1
fi

version=$(cargo metadata --no-deps --format-version 1 |
  python3 -c 'import json, sys; print(next(p["version"] for p in json.load(sys.stdin)["packages"] if p["name"] == "teller"))')
tag="v$version"

if git show-ref --verify --quiet "refs/tags/$tag"; then
  echo "Tag $tag already exists locally" >&2
  exit 1
fi

if ! remote_tag=$(git ls-remote --tags --refs origin "refs/tags/$tag"); then
  echo "Could not check whether $tag exists on origin" >&2
  exit 1
fi
if [[ -n "$remote_tag" ]]; then
  echo "Tag $tag already exists on origin" >&2
  exit 1
fi

if [[ "$dry_run" == true ]]; then
  echo "Would create and push annotated tag $tag"
  exit 0
fi

git tag -a "$tag" -m "Release $tag"
git push origin "$tag"
