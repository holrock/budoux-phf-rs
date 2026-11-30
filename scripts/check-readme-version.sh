#!/bin/bash
set -euo pipefail

# Check that every install snippet in the README asks for the X.Y of a release.
#
# scripts/release.sh runs this on the README it is about to write, before it
# changes any file. .github/workflows/release.yml runs it on the commit being
# released, which need not have been made by that script.
#
# Usage:
#   scripts/check-readme-version.sh <X.Y.Z> [readme]
#     readme: the file to check (default: README.md at the repository root)

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
  echo "Usage: $0 <X.Y.Z> [readme]"
  exit 1
fi
VERSION="$1"
README="${2:-$(cd "$(dirname "$0")/.." && pwd)/README.md}"

if ! echo "$VERSION" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "Error: version must be in X.Y.Z format (got: $VERSION)"
  exit 1
fi
REQ="${VERSION%.*}"

# index() rather than a regex: the dot in X.Y must not match any character.
awk -v req="$REQ" '
  index($0, "budoux-phf-rs = ") {
    seen = 1
    bare = "budoux-phf-rs = \"" req "\""
    table = "budoux-phf-rs = { version = \"" req "\""
    if (!index($0, bare) && !index($0, table)) {
      print "README line " NR " does not ask for \"" req "\": " $0
      bad = 1
    }
  }
  END {
    if (!seen) {
      print "README has no \"budoux-phf-rs = ...\" install snippet."
      exit 1
    }
    exit bad
  }
' "$README"
