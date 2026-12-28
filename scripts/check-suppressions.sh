#!/usr/bin/env bash
# R-087: a suppression without a `// WHY: <reason> (#N)` comment on its line
# Fits: java, typescript
#
#
# check-suppressions.sh — R-087: switching a check off needs a reason and an
# issue number, on the same line as the switch.
#
# Forms it judges:
#   Java        @SuppressWarnings(...), // NOPMD, // CHECKSTYLE:OFF
#   TypeScript  eslint-disable (every variant), @ts-expect-error
#
# Accepted:  @SuppressWarnings("unchecked") // WHY: generic array copy (#42)
#            // eslint-disable-next-line no-console -- WHY: CLI output (#7)
# Refused:   the same lines without `WHY:` or without `(#N)`.
#
# Rust needs no script: `allow_attributes_without_reason = "deny"` and
# `allow_attributes = "deny"` make the compiler refuse a bare `#[allow]`.
# ESLint's own `eslint-comments/require-description` asks for some text; only
# this script can ask that the text names an issue.
#
# A text check: a suppression built by a macro or an annotation alias escapes it.
#
# per-file: *.java *.ts *.tsx *.js *.jsx *.mjs *.cjs
#
# Usage: scripts/check-suppressions.sh [file ...]
#        default: every source file under the project root
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly SUPPRESSION='@SuppressWarnings|NOPMD|CHECKSTYLE:OFF|eslint-disable|@ts-expect-error'
readonly REASON='WHY: .*\(#[0-9]+\)'

judged() {
  case "$1" in
  *.java | *.ts | *.tsx | *.js | *.jsx | *.mjs | *.cjs) return 0 ;;
  *) return 1 ;;
  esac
}

files=()
if [ $# -gt 0 ]; then
  for given in "$@"; do
    if judged "${given}" && [ -f "${given}" ]; then files+=("${given}"); fi
  done
else
  while IFS= read -r found; do
    files+=("${found#./}")
  done < <(find . \( -name .git -o -name .worktrees -o -path '*/.claude/worktrees' -o -name node_modules -o -name build -o -name dist -o -name target -o -name .gradle \) -prune \
    -o -type f \( -name '*.java' -o -name '*.ts' -o -name '*.tsx' -o -name '*.js' -o -name '*.jsx' -o -name '*.mjs' -o -name '*.cjs' \) -print |
    LC_ALL=C sort)
fi

if [ ${#files[@]} -eq 0 ]; then
  printf '[ OK ] R-087: no Java or TypeScript sources to check (vacuous)\n'
  exit 0
fi

violations=0
for source in "${files[@]}"; do
  while IFS= read -r hit; do
    [ -n "${hit}" ] || continue
    line="${hit#*:}"
    if ! grep -qE "${REASON}" <<<"${line}"; then
      printf '[R-087] suppression without "// WHY: <reason> (#N)": %s:%s\n' "${source}" "${hit%%:*}" >&2
      violations=$((violations + 1))
    fi
  done < <(grep -nE "${SUPPRESSION}" "${source}" || true)
done

if [ "${violations}" -gt 0 ]; then
  printf '[FAIL] R-087: %s suppression(s) without a reason and an issue number\n' "${violations}" >&2
  exit 1
fi
printf '[ OK ] R-087: every suppression names its reason and issue\n'
