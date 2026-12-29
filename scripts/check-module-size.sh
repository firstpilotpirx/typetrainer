#!/usr/bin/env bash
# R-178: a module of 10,000 lines without tests gives a warning
# Fits: any
# layout: workspace
# shellcheck source-path=SCRIPTDIR
#
# Counts every line of the source files of each component (components/<name>/)
# and of each feature of a browser app (src/features/<name>/), tests left out:
# *_test.rs, src/test/, *.test.ts(x), *.spec.ts(x), tests/ and __tests__/.
#
# A module at the limit is a warning, never a failure: exit 3, which qa.sh shows
# as WARN and counts as passed (R-092). No module at the limit: exit 0.
#
# Usage: scripts/check-module-size.sh
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
. "${script_dir}/lib/workspaces.sh"
. "${script_dir}/lib/qa-color.sh"
app="$(app_workspace_path "${root}")" || exit 1
qa_color_mode auto
qa_color_palette "${QA_COLOR_MODE}"

readonly ADVISED_LINES=10000
readonly WARNING_STATUS=3

modules() {
  find "${app}/components" -mindepth 1 -maxdepth 1 -type d 2>/dev/null || true
  find "${root}" -maxdepth 7 \
    -type d \( -name '.*' -o -name node_modules -o -name target -o -name build -o -name dist \) ! -path "${root}" -prune \
    -o -type d -path '*/src/features/*' -prune -print
}

lines_of() {
  find "$1" \
    -type d \( -name '.*' -o -name node_modules -o -name target -o -name build -o -name dist \
    -o -name test -o -name tests -o -name __tests__ \) ! -path "$1" -prune \
    -o -type f \( -name '*.rs' -o -name '*.java' -o -name '*.ts' -o -name '*.tsx' \) \
    ! -name '*_test.rs' ! -name '*.test.ts' ! -name '*.test.tsx' ! -name '*.spec.ts' ! -name '*.spec.tsx' -print0 |
    xargs -0 cat | wc -l | tr -d '[:space:]'
}

thousands() {
  sed -E -e ':a' -e 's/^([0-9]+)([0-9]{3})/\1,\2/' -e 'ta' <<<"$1"
}

large=0
while IFS= read -r module; do
  lines="$(lines_of "${module}")"
  [ "${lines}" -ge "${ADVISED_LINES}" ] || continue
  large=$((large + 1))
  printf '%s⚠%s %s%s%s  %s lines without tests, advised limit %s\n%s→%s look for a second feature to split off\n' \
    "${YELLOW}" "${OFF}" "${BOLD}" "$(basename "${module}")" "${OFF}" \
    "$(thousands "${lines}")" "$(thousands "${ADVISED_LINES}")" "${CYAN}" "${OFF}"
done < <(modules | LC_ALL=C sort)

[ "${large}" -eq 0 ] || exit "${WARNING_STATUS}"
