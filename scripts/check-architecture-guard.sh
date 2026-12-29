#!/usr/bin/env bash
# R-181: a required architecture check that is missing, switched off or run by nothing
# Fits: any
#
# check-architecture-guard.sh — a project that holds this script adopted the
# architecture checks, so each one its languages require must run.
#
# architecture-checks.tsv beside it names them. A language is found by the build
# files git knows:
#   Java    build.gradle.kts, pom.xml
#   Rust    Cargo.toml
#   React   a package.json with a react dependency
#
#   missing       no such test class, rule, script or import rule
#   switched off  @Disabled (any form), @ArchIgnore or @Ignore in a test; a severity
#                 other than error in an ast-grep or dependency-cruiser rule; a
#                 script that is not executable
#   not run       a test of src/architectureTest/ with no architectureTest task; a
#                 scan rule with no ast-grep recipe; a script that no justfile, build
#                 file, package.json or script of scripts/ names
#
# A comment line names and switches off nothing. A React import rule counts as
# the config of its app exports it, so node reads that config.
#
# Needs: git; jq and node for a React project.
# Usage: scripts/check-architecture-guard.sh
# shellcheck source-path=SCRIPTDIR
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

. "${script_dir}/lib/qa-color.sh"
qa_color_mode auto
qa_color_palette "${QA_COLOR_MODE}"

readonly TABLE="${script_dir}/architecture-checks.tsv"
readonly IMPORT_CONFIG=".dependency-cruiser.cjs"

stop() {
  printf 'check-architecture-guard: %s\n' "$1" >&2
  exit 1
}

[ -f "${TABLE}" ] || stop "architecture-checks.tsv is missing beside the script; copy it from the template"
git rev-parse --git-dir >/dev/null 2>&1 || stop "${project_root} is not a git checkout, so its languages cannot be told"

FILES="$(git -c core.quotePath=false ls-files --cached --others --exclude-standard | LC_ALL=C sort -u |
  while IFS= read -r file; do [ ! -f "${file}" ] || printf '%s\n' "${file}"; done)"

files_like() {
  grep -E -- "$1" <<<"${FILES}" || true
}

code_lines() {
  local file
  while IFS= read -r file; do
    [ -z "${file}" ] || grep -vE '^[[:space:]]*(//|/?\*|#|<!--)' "${file}" || true
  done
}

react_packages() {
  local manifest
  while IFS= read -r manifest; do
    [ -n "${manifest}" ] || continue
    ! jq -e '(.dependencies.react // .devDependencies.react) != null' "${manifest}" >/dev/null || dirname "${manifest}"
  done < <(files_like '(^|/)package\.json$')
}

import_rules() {
  local folder config
  while IFS= read -r folder; do
    config="${folder#./}/${IMPORT_CONFIG}"
    [ "${folder}" != . ] || config="${IMPORT_CONFIG}"
    [ -n "${folder}" ] && [ -f "${config}" ] || continue
    node -e '
      const rules = require(require("node:path").resolve(process.argv[1])).forbidden ?? [];
      for (const rule of rules) console.log([rule.name, rule.severity ?? "warn", process.argv[1]].join("\t"));
    ' "${config}" || return 1
  done <<<"${REACT}"
}

problem() {
  PROBLEMS+=("$(printf '%s✗ %-13s%s %-30s %s\n%s→ %-13s%s %s' "${RED}" "$1" "${OFF}" "$2" "$3" "${CYAN}" "$4" "${OFF}" "$5")")
}

missing() {
  problem missing "$1" "$2" add "templates/$3"
}

judge_test() {
  local name="$1" file found off
  found="$(files_like "(^|/)src/[^/]*[tT]est/java/(.*/)?${name}\\.java$")"
  if [ -z "${found}" ]; then
    missing "$@"
    return
  fi
  while IFS= read -r file; do
    off="$(perl -ne '
      next if m{^\s*(//|/?\*)};
      if (/(\@(?:[\w.]+\.)?(?:Disabled\w*|ArchIgnore|Ignore)\b)/) { print "$1:$."; exit }' "${file}")"
    if [ -n "${off}" ]; then
      problem "switched off" "${name}" "${off%:*} at $(basename "${file}"):${off##*:}" remove "the ${off%:*} line"
      return
    fi
  done <<<"${found}"
  case "/${found}" in
  */src/architectureTest/*)
    [ -n "${ARCHITECTURE_TASK}" ] ||
      problem "not run" "${name}" "$2" register "the architectureTest task (tech-matrix-java.md)"
    ;;
  esac
}

judge_rule() {
  local name="$1" file="$3" severity
  if [ ! -f "${file}" ]; then
    missing "$@"
    return
  fi
  severity="$(grep -nE '^severity:' "${file}" | head -1 || true)"
  if ! grep -qE '^[0-9]+:severity:[[:space:]]*["'\'']?error["'\'']?[[:space:]]*(#.*)?$' <<<"${severity}"; then
    problem "switched off" "${name}" "${severity:+${severity#*:} at }${file}${severity:+:${severity%%:*}}" set "severity: error"
  elif [ "$4" = scan-rule ] && [ -z "${SCAN_RECIPE}" ]; then
    problem "not run" "${name}" "$2" add "an ast-grep recipe to the justfile (tech-matrix-rust.md)"
  fi
}

judge_import() {
  local name="$1" severity="" config="" rule rule_severity rule_config line
  while IFS=$'\t' read -r rule rule_severity rule_config; do
    [ "${rule}" = "${name}" ] || continue
    [ -z "${severity}" ] || [ "${severity}" = error ] || continue
    severity="${rule_severity}"
    config="${rule_config}"
  done <<<"${IMPORTS}"
  if [ -z "${severity}" ]; then
    missing "$@"
  elif [ "${severity}" != error ]; then
    line="$(grep -nF -- "\"${name}\"" "${config}" | head -1 || true)"
    problem "switched off" "${name}" "severity: ${severity} at ${config}${line:+:${line%%:*}}" set 'severity: "error"'
  fi
}

judge_script() {
  local name="$1" file="scripts/$1"
  if [ ! -f "${file}" ]; then
    missing "$@"
  elif [ ! -x "${file}" ]; then
    problem "switched off" "${name}" "not executable: ${file}" run "chmod +x ${file}"
  elif ! grep -qF -- "${name}" <<<"${RUNNERS}"; then
    problem "not run" "${name}" "$2" run "${file} in a stage of scripts/qa.sh"
  fi
}

judge_language() {
  local language="$1" title="$2" row check protects template kind required=0
  PROBLEMS=()
  while IFS=$'\t' read -r row check protects template kind; do
    [ "${row}" = "${language}" ] || continue
    required=$((required + 1))
    case "${kind}" in
    archunit) judge_test "${check}" "${protects}" "${template}" ;;
    link-rule | scan-rule) judge_rule "${check}" "${protects}" "${template}" "${kind}" ;;
    import-rule) judge_import "${check}" "${protects}" "${template}" ;;
    script) judge_script "${check}" "${protects}" "${template}" ;;
    *) stop "architecture-checks.tsv: ${check} has the unknown kind \"${kind}\"" ;;
    esac
  done <"${TABLE}"
  [ "${required}" -gt 0 ] || stop "architecture-checks.tsv names no check of a ${title} project; copy it from the template"
  [ ${#PROBLEMS[@]} -gt 0 ] || return 0
  [ "${failed}" -eq 0 ] || printf '\n'
  printf '%s project: %d of %d architecture checks do not run\n' "${title}" "${#PROBLEMS[@]}" "${required}"
  printf '%s\n' "${PROBLEMS[@]}"
  failed=1
}

if [ -n "$(files_like '(^|/)package\.json$')" ]; then
  command -v jq >/dev/null || stop "jq is not installed, so a React project cannot be told"
fi
REACT="$(react_packages)" || stop "a package.json cannot be read"
IMPORTS=""
if [ -n "${REACT}" ]; then
  command -v node >/dev/null || stop "node is not installed, so ${IMPORT_CONFIG} cannot be read"
  IMPORTS="$(import_rules)" || stop "${IMPORT_CONFIG} cannot be read"
fi
ARCHITECTURE_TASK="$(files_like '(^|/)(pom\.xml|[^/]*\.gradle(\.kts)?)$' | code_lines |
  grep -vE 'sourceSets|configurations' | grep -E '"architectureTest"|architectureTest by tasks|>architectureTest<' || true)"
SCAN_RECIPE="$(files_like '(^|/)\.?[jJ]ustfile$' | code_lines | grep -E '^ast-grep([[:space:]][^:]*)?:' || true)"
RUNNERS="$(files_like '(^|/)(\.?[jJ]ustfile|package\.json|pom\.xml|[^/]*\.gradle(\.kts)?)$|^scripts/(lib/)?[^/]+\.sh$' |
  grep -vE '/check-[^/]*\.sh$' | code_lines)"

failed=0
[ -z "$(files_like '(^|/)(build\.gradle\.kts|pom\.xml)$')" ] || judge_language java Java
[ -z "$(files_like '(^|/)Cargo\.toml$')" ] || judge_language rust Rust
[ -z "${REACT}" ] || judge_language react React
exit "${failed}"
