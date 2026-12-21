#!/usr/bin/env bash
# Mode A release: pick the next version from the latest v* tag on the remote, then push the current
# branch and the v<version> tag together -> CI builds. The tag is the version (Docker: image tag,
# Swift: MARKETING_VERSION), so nothing in the repo is edited.
# Usage: ./push-tag.sh              # menu: patch / minor / major
#        ./push-tag.sh minor        # or patch | major | 1.2.3 — no menu, still asks to confirm
set -euo pipefail

REMOTE=origin

fail() { echo "❌ $*" >&2; exit 1; }
semver_sort() { sort -t. -k1,1n -k2,2n -k3,3n; }
ver_gt() { [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | semver_sort | tail -1)" = "$1" ]; }

BRANCH=$(git symbolic-ref --short -q HEAD) || fail "Detached HEAD — check out a branch first."
[ -z "$(git status --porcelain)" ] || fail "Working tree is not clean — commit first so the tag points at what you meant to ship."

echo "Fetching ${REMOTE}..."
git fetch --quiet "$REMOTE"
if git rev-parse -q --verify "refs/remotes/${REMOTE}/${BRANCH}" >/dev/null; then
  [ "$(git rev-list --count "HEAD..${REMOTE}/${BRANCH}")" = 0 ] || \
    fail "${BRANCH} is behind ${REMOTE}/${BRANCH} — pull first."
fi

# The remote is the source of truth: a local tag that was never pushed doesn't count.
LATEST=$(git ls-remote --tags --refs "$REMOTE" 'v*' | sed 's#.*refs/tags/v##' \
  | grep -E '^[0-9]+\.[0-9]+\.[0-9]+$' | semver_sort | tail -1 || true)
LATEST=${LATEST:-0.0.0}

IFS=. read -r MA MI PA <<<"$LATEST"
PATCH_V="${MA}.${MI}.$((PA + 1))"
MINOR_V="${MA}.$((MI + 1)).0"
MAJOR_V="$((MA + 1)).0.0"

CHOICE="${1:-}"
if [ -z "$CHOICE" ]; then
  echo "Latest tag on ${REMOTE}: v${LATEST}"
  echo "  1) patch → v${PATCH_V}"
  echo "  2) minor → v${MINOR_V}"
  echo "  3) major → v${MAJOR_V}"
  read -rp "Bump [1]: " CHOICE
fi

case "${CHOICE:-1}" in
  1|patch) VERSION=$PATCH_V ;;
  2|minor) VERSION=$MINOR_V ;;
  3|major) VERSION=$MAJOR_V ;;
  *)
    VERSION=${CHOICE#v}
    [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "Unknown choice: ${CHOICE} (use patch | minor | major | X.Y.Z)"
    ver_gt "$VERSION" "$LATEST" || fail "v${VERSION} is not higher than the latest tag v${LATEST}."
    ;;
esac
TAG="v${VERSION}"

if git rev-parse -q --verify "refs/tags/${TAG}" >/dev/null; then
  fail "Tag ${TAG} already exists locally but not on ${REMOTE} — delete it (git tag -d ${TAG}) or pick another version."
fi

echo
echo "  tag   ${TAG} → $(git log -1 --format='%h %s')"
echo "  push  ${BRANCH} + ${TAG} → ${REMOTE}"
read -rp "Continue? [y/N] " OK
[[ "$OK" =~ ^[Yy]$ ]] || { echo "Cancelled."; exit 0; }

git tag -a "$TAG" -m "$TAG"
# --atomic: the branch and the tag land together or not at all.
if ! git push --atomic "$REMOTE" "HEAD:refs/heads/${BRANCH}" "refs/tags/${TAG}"; then
  git tag -d "$TAG" >/dev/null
  fail "Push failed — the local tag was removed."
fi
echo "✅ Pushed ${TAG} — CI is building."
