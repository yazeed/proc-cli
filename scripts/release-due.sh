#!/bin/sh
# Is a release due? Applies RELEASE.md's "When to release" to CHANGELOG.md.
#
#   scripts/release-due.sh
#
# Lists the [Unreleased] entries that change proc. An entry that doesn't ends
# with "Nothing changed in proc" (or "Nothing changed in what proc does"): the
# website, blog posts, CI, release tooling and docs are live from main or never
# reach users, so they never call for a release on their own. Whether a listed
# entry calls for one now is the judgement RELEASE.md describes; this prints
# the entries and the questions, and writes nothing.
set -eu

cd "$(dirname "$0")/.."

tag=$(git describe --tags --abbrev=0)
date=$(git log -1 --format=%ad --date=short "$tag")
echo "Last release: $tag ($date), $(git rev-list --count "$tag"..HEAD) commits since"
echo

entries=$(awk '
  /^## \[Unreleased\]/ { on = 1; next }
  /^## \[/             { on = 0 }
  on && /^- \*\*/ && !/Nothing changed in (proc|what proc)/ {
    title = $0
    sub(/^- \*\*/, "", title)
    sub(/\*\*.*/, "", title)
    print "  - " title
  }
' CHANGELOG.md)

if [ -z "$entries" ]; then
  echo "No release due: nothing in [Unreleased] changes proc."
  exit 0
fi

echo "These [Unreleased] entries change proc and reach users only through a release:"
echo "$entries"
cat <<'EOF'

A patch release is due now if any of them fixes, in the released version:
  1. a security advisory that reaches users (code or an image proc ships, on a path proc runs)
  2. a wrong answer or a wrong action (the wrong process, exit code or JSON)
  3. a channel that can't install it
Otherwise they ship with their milestone (ROADMAP.md), while its plan has an
estimated finish that hasn't passed. RELEASE.md, "When to release", has the rule.
EOF
