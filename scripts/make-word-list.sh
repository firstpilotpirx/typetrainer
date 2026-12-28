#!/usr/bin/env bash
# Makes the built-in word list (app/app/components/typing/words/words.txt) from SCOWL.
#
# Downloads the npm package wordlist-english at its pinned version, checks it against
# its pinned digest, keeps the words described in words/SOURCE.md and writes exactly
# 5000 of them. The same input always gives the same list.
#
# Usage: scripts/make-word-list.sh [output file]
set -euo pipefail

readonly VERSION="1.2.1"
readonly SHA512="vaiQQiu95UeON0WZFtiTrWfZmIiUd2rhrhMCBeEzwq3oTVzHCX8naGCqv/smSspE9kH2sN+E8lZyV0JZjqSzGw=="
readonly WANTED=5000

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
words_dir="${root}/app/app/components/typing/words"
output="${1:-${words_dir}/words.txt}"

work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

curl --fail --silent --show-error --output "${work}/package.tgz" \
  "https://registry.npmjs.org/wordlist-english/-/wordlist-english-${VERSION}.tgz"
actual="$(openssl dgst -sha512 -binary "${work}/package.tgz" | openssl base64 -A)"
if [ "${actual}" != "${SHA512}" ]; then
  echo "make-word-list: wordlist-english ${VERSION} has an unexpected digest: ${actual}" >&2
  exit 1
fi
tar -xzf "${work}/package.tgz" -C "${work}"

jq --null-input --raw-output \
  --argjson wanted "${WANTED}" \
  --rawfile blocked "${words_dir}/blocked-words.txt" \
  --slurpfile common "${work}/package/english-words-10.json" \
  --slurpfile common_american "${work}/package/american-words-10.json" \
  --slurpfile next "${work}/package/english-words-20.json" \
  --slurpfile next_american "${work}/package/american-words-20.json" '
    ($blocked | split("\n")) as $blocked
    | def kept: unique | map(select(test("^([a-z]{2,12}|a)$"))) - $blocked;
      ($common[0] + $common_american[0] | kept) as $first
    | (($next[0] + $next_american[0] | kept) - $first) as $rest
    | ($wanted - ($first | length)) as $missing
    | if $missing < 0 or $missing > ($rest | length) then
        error("cannot make \($wanted) words of \($first | length) and \($rest | length)")
      else
        $first + [range($missing) | $rest[. * ($rest | length) / $missing | floor]]
      end
    | sort[]
  ' >"${work}/words.txt"

count="$(sort -u "${work}/words.txt" | wc -l | tr -d ' ')"
if [ "${count}" -ne "${WANTED}" ]; then
  echo "make-word-list: ${count} different words instead of ${WANTED}" >&2
  exit 1
fi
mv "${work}/words.txt" "${output}"
chmod 644 "${output}"
echo "✓ ${count} words in ${output#"${root}/"}"
