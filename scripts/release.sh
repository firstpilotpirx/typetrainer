#!/usr/bin/env bash
# Releases the version of app/app/Cargo.toml and moves the permanent run on this computer to it.
#
# Builds the program first, so a version that does not build never gets a tag. Then it makes and
# pushes the tag vX.Y.Z, publishes the GitHub release, and runs `typetrainer service update` with
# the program just built. A failed update does not fail the release, which is public by then: the
# previous version goes on running. No check runs here: they ran before the merge on this code.
#
# `kit release` runs it in a clean checkout of the released commit of main.
#
# Usage: scripts/release.sh
set -euo pipefail

readonly REMOTE="origin"
readonly BASE="main"
readonly MANIFEST="app/app/Cargo.toml"
readonly PROGRAM="app/app/target/release/typetrainer"
readonly RUNNING_PROGRAM=".local/share/typetrainer/service/typetrainer"

cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() {
  echo "✗ release: $1" >&2
  exit 1
}

version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "${MANIFEST}")"
[[ "${version}" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "no version in ${MANIFEST}"
readonly tag="v${version}"

[ -z "$(git status --porcelain)" ] || fail "there are changes without a commit"
git fetch --quiet --tags "${REMOTE}" "${BASE}"
git merge-base --is-ancestor HEAD "${REMOTE}/${BASE}" || fail "this commit is not on ${REMOTE}/${BASE}"
! git rev-parse --quiet --verify "refs/tags/${tag}" >/dev/null ||
  fail "${tag} exists already; raise the version in ${MANIFEST} first"

just build || fail "${version} does not build; no tag was made"
built="$("${PROGRAM}" --version)" || fail "the built program does not start; no tag was made"
[ "${built}" = "typetrainer ${version}" ] || fail "the built program is '${built}', not ${version}; no tag was made"

publish=(gh release create "${tag}" --title "${tag}" --generate-notes --verify-tag)
update=("${PROGRAM}" service update)
git tag -a "${tag}" -m "${tag}"
git push --quiet "${REMOTE}" "${tag}" ||
  fail "the tag ${tag} is only here; run: git push ${REMOTE} ${tag} && ${publish[*]} && ${update[*]}"
"${publish[@]}" || fail "the tag ${tag} is pushed; run: ${publish[*]} && ${update[*]}"
echo "✓ released ${tag}"

"${update[@]}" || {
  echo "⚠ ${tag} is released, but the trainer on this computer was not updated" >&2
  [ ! -x "${HOME}/${RUNNING_PROGRAM}" ] || echo "  see its state: ~/${RUNNING_PROGRAM} service status" >&2
}
