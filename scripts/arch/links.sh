#!/usr/bin/env bash
# R-177: what every language part of the module link check shares: sources, matches, output
# Fits: any
#
# Sourced by check-module-links.sh after lib.sh; each language part reports its
# broken links through `broken`.
# shellcheck source-path=SCRIPTDIR
#
# Functions:
#   bold <name>            the name as a title shows it
#   broken <module> <title> <where> <source> <mark> <advice>
#                          records one broken link: the module at fault, what is
#                          wrong, the place from the root of the checked tree, the
#                          source line, the part of it to mark, what to do; an
#                          empty <where> or <source> leaves its line out
#   link_records <folder>  `broken` for each record on stdin, its fields split by
#                          the unit separator: module, title, file from <folder>,
#                          line, source, mark, advice; the line `name:<crate>` is
#                          found in a manifest, `import:<path>` in a web source
#   link_matches <rule ...>
#                          the matches of ast-grep/<rule>.yml as JSON, in the files
#                          given on stdin, NUL after each, from the root of the tree;
#                          they run as warnings, so a match leaves the status 0
#                          and any other status is a fault
#   project_sources <glob ...>
#                          the source files of the whole tree, NUL after each, from
#                          its root; tests and build output left out
#   browser_apps           every folder with a package.json that uses react and
#                          with src/features/ or src/app/
#   banned_folders [file ...]
#                          source folders named utils, common or helpers, of the
#                          whole tree or of the given files

SUBJECTS=()
LINK_RULES="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/ast-grep"
. "$(dirname "${BASH_SOURCE[0]}")/../lib/qa-color.sh"
qa_color_mode auto
qa_color_palette "${QA_COLOR_MODE}"

bold() {
  printf '%s%s%s' "${BOLD}" "$1" "${OFF}"
}

broken() {
  local where="$3" source="$4" mark="$5" block
  block="${RED}✗${OFF} $2"$'\n'
  [ -z "${where}" ] || block="${block}  ${CYAN}${where}${OFF}"$'\n'
  if [ -n "${source}" ]; then
    [ -z "${mark}" ] || source="${source/"${mark}"/${RED}${mark}${OFF}}"
    block="${block}  ${source}"$'\n'
  fi
  FAILURES+=("${block}${CYAN}→${OFF} $6"$'\n')
  SUBJECTS+=("$1")
}

link_manifest_line() {
  awk -v name="$2" 'index($0, name) == 1 && substr($0, length(name) + 1) ~ /^[ .=]/ { print NR; exit }' "$1"
}

link_import_line() {
  awk -v path="$2" '
    index($0, "\"" path "\"") || index($0, "\047" path "\047") {
      if (/(^|[^A-Za-z])(from|import|require)([^A-Za-z]|$)/) { print NR; exit }
    }' "$1"
}

link_records() {
  local folder="$1" subject title file line source mark advice
  while IFS=$'\x1f' read -r subject title file line source mark advice; do
    [ -n "${subject}" ] || continue
    case "${line}" in
    name:*) line="$(link_manifest_line "${folder}/${file}" "${line#name:}")" ;;
    import:*)
      line="$(link_import_line "${folder}/${file}" "${line#import:}")"
      [ -z "${line}" ] || source="$(awk -v row="${line}" 'NR == row { sub(/^[ \t]+/, ""); print; exit }' "${folder}/${file}")"
      ;;
    esac
    broken "${subject}" "${title}" "$(relative "${folder}/${file}")${line:+:${line}}" "${source}" "${mark}" "${advice}"
  done
}

link_matches() {
  local rule rules=""
  command -v ast-grep >/dev/null || {
    printf 'check-module-links: ast-grep is not installed (the tech matrix names its version)\n' >&2
    return 1
  }
  for rule in "$@"; do
    [ -f "${LINK_RULES}/${rule}.yml" ] || {
      printf 'check-module-links: ast-grep/%s.yml is missing; copy it from the template\n' "${rule}" >&2
      return 1
    }
    rules="${rules}---"$'\n'"$(cat "${LINK_RULES}/${rule}.yml")"$'\n'
  done
  (cd "${ROOT}" && xargs -0 ast-grep scan --inline-rules "${rules#---$'\n'}" --warning --json=stream)
}

project_sources() {
  local name names=()
  for name in "$@"; do names+=(-o -name "${name}"); done
  (cd "${ROOT}" && find . \
    -type d \( -name '.?*' -o -name target -o -name build -o -name dist -o -name web-dist -o -name node_modules \
    -o -name test -o -name tests -o -name __tests__ -o -path '*/src/*[tT]est' \) -prune \
    -o -type f \( "${names[@]:1}" \) -print0) | perl -0pe 's/^\.\///'
}

browser_apps() {
  local manifest app
  while IFS= read -r -d '' manifest; do
    app="${ROOT}/${manifest}"
    app="${app%/package.json}"
    [ -d "${app}/src/features" ] || [ -d "${app}/src/app" ] || continue
    if jq -e '[.dependencies, .devDependencies, .peerDependencies | .react?] | any' "${app}/package.json" >/dev/null; then
      printf '%s\n' "${app}"
    fi
  done < <(project_sources package.json)
}

summary() {
  local links="${#FAILURES[@]}" modules link="links" component="components"
  modules="$(printf '%s\n' "${SUBJECTS[@]}" | LC_ALL=C sort -u | grep -c .)"
  [ "${links}" -ne 1 ] || link="link"
  [ "${modules}" -ne 1 ] || component="component"
  printf '%s%d broken %s in %d %s%s' "${BOLD}" "${links}" "${link}" "${modules}" "${component}" "${OFF}"
}

source_files() {
  local part roots=() app
  for part in apps components infra kernel; do
    [ ! -d "${APP}/${part}" ] || roots+=("${APP}/${part}")
  done
  while IFS= read -r app; do roots+=("${app}/src"); done < <(browser_apps)
  if [ ${#roots[@]} -gt 0 ]; then
    find "${roots[@]}" \
      -type d \( -name '.*' -o -name target -o -name build -o -name dist -o -name web-dist -o -name node_modules \
      -o -name test -o -name tests -o -name __tests__ \) -prune \
      -o -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.tsx' \) -print
  fi
  project_sources '*.java' | tr '\0' '\n'
}

banned_folders() {
  local folder module
  while IFS= read -r folder; do
    [ -n "${folder}" ] || continue
    module="$(cut -d/ -f1-2 <<<"${folder#"${APP_DIR}"/}")"
    broken "${module#components/}" "a source folder is named $(bold "${folder##*/}")" \
      "${folder}" "" "" "name it after what its code does, or move the code to its one user"
  done < <(
    if [ $# -gt 0 ]; then printf '%s\n' "$@"; else source_files; fi |
      ROOT="${ROOT}" perl -ne '
        chomp; s/^\Q$ENV{ROOT}\E\///;
        next if m{(^|/)(tests?|__tests__)/|/src/[^/]*[tT]est/};
        while (/\G.*?\/(utils|common|helpers)(?=\/)/g) { print substr($_, 0, pos), "\n" }
      ' | LC_ALL=C sort -u
  )
}
