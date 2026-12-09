#!/bin/bash
set -euo pipefail

# Print the version a release workflow run is for, and the tag that names it,
# as VERSION= and TAG= lines on stdout. Everything else goes to stderr, so the
# output can be appended to $GITHUB_ENV as it is.
#
# On a tag ref the tag names the version. On a branch the checked-out commit
# does, never a workflow input: the tag is then derived from the files it will
# point at, so the two cannot disagree.
#
# Both jobs of .github/workflows/release.yml run this on their own checkout.
# The job that publishes works the version out again rather than take it from
# the job that builds, which runs tools this repository does not control.
#
# Usage, with GITHUB_REF_TYPE and GITHUB_REF_NAME set as GitHub Actions sets them:
#   scripts/release-version.sh >> "$GITHUB_ENV"

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

: "${GITHUB_REF_TYPE:?must be set (tag or branch)}"
: "${GITHUB_REF_NAME:?must be set (the tag or branch name)}"

if [ "$GITHUB_REF_TYPE" = tag ]; then
  TAG="$GITHUB_REF_NAME"
  VERSION="${TAG#v}"
  source="tag $TAG"
else
  # `|| true`: with no such line, let the check below say so, rather than
  # have pipefail end the script here without a word.
  VERSION="$(grep -m1 '^version = ' lib/Cargo.toml | sed -E 's/^version = "(.*)"/\1/' || true)"
  TAG="v$VERSION"
  source="lib/Cargo.toml on $GITHUB_REF_NAME"
fi

# [[ =~ ]] rather than grep: grep matches line by line, and would pass a value
# with a newline in it as long as one of its lines looked like a version.
if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || [ "$TAG" != "v$VERSION" ]; then
  {
    echo "No X.Y.Z version from $source: '$VERSION'."
    echo "Run this workflow against a vX.Y.Z tag, or against the default branch"
    echo "once a 'release: vX.Y.Z' commit (scripts/release.sh) has been merged."
  } >&2
  exit 1
fi

echo "Releasing $TAG, version taken from $source." >&2
echo "VERSION=$VERSION"
echo "TAG=$TAG"
