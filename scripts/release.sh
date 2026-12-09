#!/bin/bash
set -euo pipefail

# Prepare a release in a single, reviewable commit:
#   - bump version in lib/Cargo.toml and wasm/Cargo.toml
#   - refresh Cargo.lock
#   - point the README's install snippets at the new X.Y
#   - promote the CHANGELOG "[Unreleased]" section to "[VERSION] - <date>"
#   - commit everything as "release: vVERSION"
#
# Nothing is pushed and no tag is made. Run it on a branch: main takes no direct
# pushes, so the commit reaches it through a pull request, and the tag belongs
# on the commit that merge puts on main, which does not exist yet.
# RELEASING.md has the steps from there; the release itself is
# .github/workflows/release.yml (build/test/publish only), started by pushing
# the tag or from the Actions tab.

usage() {
  echo "Usage: $0 <version>"
  echo "  Example: $0 0.1.8"
  exit 1
}

[ $# -eq 1 ] || usage
VERSION="$1"

if ! echo "$VERSION" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "Error: version must be in X.Y.Z format (got: $VERSION)"
  exit 1
fi

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"

TAG="v$VERSION"
TODAY="$(date +%Y-%m-%d)"
CHANGELOG="CHANGELOG.md"
README="README.md"

# Preconditions.
# The default branch as origin names it; a clone that never recorded it (one
# made with `git init` + `git remote add`) falls back to main.
DEFAULT_BRANCH="$(git symbolic-ref -q --short refs/remotes/origin/HEAD || true)"
DEFAULT_BRANCH="${DEFAULT_BRANCH#origin/}"
DEFAULT_BRANCH="${DEFAULT_BRANCH:-main}"
BRANCH="$(git symbolic-ref -q --short HEAD || true)"
if [ -z "$BRANCH" ]; then
  echo "Error: HEAD is detached. Start a branch for the release commit first."
  exit 1
fi
if [ "$BRANCH" = "$DEFAULT_BRANCH" ]; then
  echo "Error: on $DEFAULT_BRANCH, which takes no direct pushes."
  echo "Start a branch for the release commit first:  git switch -c release-$TAG"
  exit 1
fi
if ! git diff --quiet || ! git diff --cached --quiet; then
  echo "Error: working tree is not clean. Commit or stash changes first."
  exit 1
fi
if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then
  echo "Error: tag $TAG already exists."
  exit 1
fi
if ! grep -qE '^## \[Unreleased\]' "$CHANGELOG"; then
  echo "Error: no '## [Unreleased]' section in $CHANGELOG. Add your changes there first."
  exit 1
fi

# The README with its install snippets pointed at this release. They name a
# version requirement (X.Y), and until the release commit they must keep naming
# the last published one, so nothing else may bump them.
# Built and checked here, while the tree is still clean: a snippet the rewrite
# does not recognise would otherwise go out naming the old version.
README_NEW="$(mktemp)"
awk -v req="${VERSION%.*}" '
  {
    gsub(/budoux-phf-rs = "[0-9]+\.[0-9]+"/, "budoux-phf-rs = \"" req "\"")
    gsub(/budoux-phf-rs = \{ version = "[0-9]+\.[0-9]+"/, "budoux-phf-rs = { version = \"" req "\"")
    print
  }
' "$README" > "$README_NEW"
if ! scripts/check-readme-version.sh "$VERSION" "$README_NEW"; then
  rm -f "$README_NEW"
  echo "Error: cannot point the install snippets in $README at ${VERSION%.*}."
  echo "Write them as 'budoux-phf-rs = \"X.Y\"' or 'budoux-phf-rs = { version = \"X.Y\", ... }'."
  exit 1
fi

# Bump the [package] version of a Cargo.toml in place.
# awk rather than `sed -i`: the latter needs a backup suffix on BSD/macOS sed,
# and "^version = " on its own would also match a dependency's version line.
bump_version() {
  local file="$1" tmp
  tmp="$(mktemp)"
  awk -v ver="$VERSION" '
    /^\[/ { in_package = ($0 == "[package]") }
    in_package && /^version = / && !done { print "version = \"" ver "\""; done = 1; next }
    { print }
  ' "$file" > "$tmp"
  # Write back through the original file so its mode survives; `mv` from a
  # mktemp file would leave it at 0600.
  cat "$tmp" > "$file"
  rm -f "$tmp"
}

bump_version lib/Cargo.toml
bump_version wasm/Cargo.toml
echo "Updated lib/Cargo.toml and wasm/Cargo.toml to $VERSION"

# Refresh Cargo.lock for both workspace crates.
cargo update -p budoux-phf-rs
cargo update -p budoux-phf-rs-wasm

# Write the README prepared above.
cat "$README_NEW" > "$README"
rm -f "$README_NEW"
echo "Pointed $README at ${VERSION%.*}"

# Promote [Unreleased] -> [VERSION] - date, and open a fresh [Unreleased] above it.
CHANGELOG_TMP="$(mktemp)"
awk -v ver="$VERSION" -v today="$TODAY" '
  /^## \[Unreleased\]/ && !done {
    print
    print ""
    print "## [" ver "] - " today
    done = 1
    next
  }
  { print }
' "$CHANGELOG" > "$CHANGELOG_TMP"
cat "$CHANGELOG_TMP" > "$CHANGELOG"
rm -f "$CHANGELOG_TMP"
echo "Promoted CHANGELOG [Unreleased] -> [$VERSION] - $TODAY"

# One commit. No tag: see the header.
git add lib/Cargo.toml wasm/Cargo.toml Cargo.lock "$CHANGELOG" "$README"
git commit -m "release: $TAG"

echo
echo "Committed the release of $TAG on $BRANCH. Review it, then get it onto"
echo "$DEFAULT_BRANCH through a pull request:"
echo "  git show"
echo "  git push -u origin HEAD"
echo "Once it is merged, start the release as RELEASING.md describes."
