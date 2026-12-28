#!/usr/bin/env bash
# R-179: a generated API file (the OpenAPI description, the frontend's schemas) that its source no longer generates
# Fits: any
#
# check-api-chain.sh — R-179: the API description is generated from the backend
# code and the frontend's schemas from that description; both are committed.
#
# `api-chain.tsv` in the project root names the steps in their order, one row
# each, tabs between: step, command (run from the root), generated path (a file
# or a folder, from the root). A line that opens with `#` is a comment:
#   openapi	cargo run --quiet --bin openapi	api/openapi.yaml
#   schemas	pnpm --dir web exec orval	web/src/shared/api/schemas.ts
#
# The check copies every generated path aside, runs the commands in order,
# compares each path with its copy, and puts the copies back whatever happens: an
# outdated file, a failing command, an interrupt. So it changes no committed file
# and the files it names are still the old ones. A command runs in a process
# group of its own, which an interrupt stops before the files go back.
#
# It fails too on a path git ignores, and on an OpenAPI file (3.x) beside no
# chain, or beside a chain where no step generates one.
#
# Vacuous: no api-chain.tsv and no OpenAPI file → exit 0.
#
# Usage: scripts/check-api-chain.sh
# shellcheck source-path=SCRIPTDIR
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

. "${script_dir}/lib/qa-color.sh"
qa_color_mode
qa_color_palette "${QA_COLOR_MODE}"

readonly CHAIN="api-chain.tsv"
readonly OPENAPI_VERSION='(^|[{,])[[:space:]]*["'\'']?openapi["'\'']?[[:space:]]*:[[:space:]]*["'\'']?3\.[0-9]'

broken() {
  printf '%s✗%s %s\n  %s%s%s\n%s→%s %s\n' "${RED}" "${OFF}" "$1" "${CYAN}" "$2" "${OFF}" "${CYAN}" "${OFF}" "$3"
}

openapi_files() {
  local file
  git ls-files -z --cached --others --exclude-standard -- '*.yaml' '*.yml' '*.json' |
    while IFS= read -r -d '' file; do
      if [ -f "${file}" ] && grep -qE "${OPENAPI_VERSION}" "${file}"; then printf '%s\n' "${file}"; fi
    done
}

git rev-parse --git-dir >/dev/null 2>&1 || {
  echo "check-api-chain: ${project_root} is not a git checkout, so its committed files cannot be told" >&2
  exit 1
}

steps=()
commands=()
paths=()
line=0
malformed() {
  broken "${CHAIN} line ${line}: $1" "${CHAIN}:${line}" "write: step, command, generated path inside the project, with one tab between"
  exit 1
}
if [ -f "${CHAIN}" ]; then
  while IFS= read -r row || [ -n "${row}" ]; do
    line=$((line + 1))
    case "${row}" in '' | \#*) continue ;; esac
    step="${row%%$'\t'*}" path="${row##*$'\t'}"
    command="${row#*$'\t'}"
    command="${command%$'\t'*}"
    [ "${row}" = "${step}"$'\t'"${command}"$'\t'"${path}" ] || malformed "not three fields"
    case "${command}" in *$'\t'*) malformed "more than three fields" ;; esac
    path="${path%/}"
    [ -n "${step}" ] && [ -n "${command}" ] && [ -n "${path}" ] || malformed "an empty field"
    case "/${path}/" in //* | */../* | */./* | */.git/*) malformed "the path ${path} is not a plain path inside the project" ;; esac
    steps+=("${step}")
    commands+=("${command}")
    paths+=("${path}")
  done <"${CHAIN}"
fi

descriptions="$(openapi_files)"
generated=0
[ "${#paths[@]}" -eq 0 ] || for path in "${paths[@]}"; do
  while IFS= read -r file; do
    case "${file}" in "${path}" | "${path}"/*) generated=1 ;; esac
  done <<<"${descriptions}"
done
if [ -n "${descriptions}" ] && [ "${generated}" -eq 0 ]; then
  broken "an API description that nothing generates" "${descriptions//$'\n'/$'\n'  }" \
    "declare the step that generates it in ${CHAIN}: step, command, generated path, with one tab between"
  exit 1
fi
if [ "${#steps[@]}" -eq 0 ]; then
  echo "no API description, nothing to compare"
  exit 0
fi

for index in "${!paths[@]}"; do
  if git check-ignore -q -- "${paths[index]}"; then
    broken "${steps[index]}: git ignores the generated file" "${paths[index]}" "take it out of .gitignore and commit it"
    exit 1
  fi
done

saved="$(mktemp -d "${TMPDIR:-/tmp}/qa-api-chain.XXXXXX")"
running=""
made=()
restoring=0

stop_command() {
  [ -n "${running}" ] || return 0
  kill -TERM -- "-${running}" 2>/dev/null || true
  wait "${running}" 2>/dev/null || true
  kill -KILL -- "-${running}" 2>/dev/null || true
  running=""
}

restore() {
  local index path lost=0
  [ "${restoring}" -eq 1 ] || return 0
  for index in "${!paths[@]}"; do
    path="${paths[index]}"
    rm -rf -- "${path}" || lost=1
    [ -e "${saved}/${index}" ] || continue
    mkdir -p -- "$(dirname "${path}")" && cp -Rp "${saved}/${index}" "${path}" || lost=1
  done
  [ "${#made[@]}" -eq 0 ] || for path in "${made[@]}"; do
    [ ! -d "${path}" ] || find "${path}" -type d -empty -delete
  done
  if [ "${lost}" -ne 0 ]; then
    echo "check-api-chain: a committed file was not put back; its copy is in ${saved}" >&2
    return 1
  fi
}

finish() {
  local status=$?
  trap '' INT TERM HUP
  stop_command
  restore || exit 1
  rm -rf "${saved}"
  exit "${status}"
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

for index in "${!paths[@]}"; do
  path="${paths[index]}"
  if [ -e "${path}" ]; then
    cp -Rp "${path}" "${saved}/${index}"
    continue
  fi
  parent="$(dirname "${path}")"
  top=""
  while [ ! -e "${parent}" ]; do
    top="${parent}"
    parent="$(dirname "${parent}")"
  done
  [ -z "${top}" ] || made+=("${top}")
done
restoring=1

run_step() {
  local status=0
  set -m
  bash -c "$1" </dev/null >"$2" 2>&1 &
  running=$!
  set +m
  wait "${running}" || status=$?
  running=""
  return "${status}"
}

outdated=0
outdated_steps=0
for index in "${!steps[@]}"; do
  step="${steps[index]}" command="${commands[index]}" path="${paths[index]}" before="${saved}/${index}"
  status=0
  run_step "${command}" "${saved}/log" || status=$?
  if [ "${status}" -ne 0 ]; then
    cat "${saved}/log"
    broken "${step}: the command failed with exit code ${status}" "${path}" "fix it: ${command}"
    exit 1
  fi
  if [ ! -e "${path}" ]; then
    broken "${step}: the command wrote nothing to this path" "${path}" "fix the command or the path in ${CHAIN}: ${command}"
    exit 1
  fi
  if [ ! -e "${before}" ]; then
    broken "${step}: the generated file is not committed" "${path}" "run ${command} and commit the result"
    outdated=$((outdated + 1))
    outdated_steps=$((outdated_steps + 1))
    continue
  fi
  changed=""
  if [ -d "${path}" ] && [ -d "${before}" ]; then
    while IFS= read -r file; do
      cmp -s "${before}/${file}" "${path}/${file}" || changed="${changed}${path}/${file}"$'\n'
    done < <({ (cd "${before}" && find . ! -type d) && (cd "${path}" && find . ! -type d); } | sed 's#^\./##' | LC_ALL=C sort -u)
  else
    cmp -s "${before}" "${path}" || changed="${path}"$'\n'
  fi
  [ -n "${changed}" ] || continue
  changed="${changed%$'\n'}"
  outdated=$((outdated + $(wc -l <<<"${changed}")))
  outdated_steps=$((outdated_steps + 1))
  broken "${step}: the code no longer generates the committed file" "${changed//$'\n'/$'\n'  }" "run ${command} and commit the result"
done

plural() { if [ "$1" -eq 1 ]; then printf '%d %s' "$1" "$2"; else printf '%d %ss' "$1" "$2"; fi; }
if [ "${outdated}" -gt 0 ]; then
  printf '\n%s in %s\n' "$(plural "${outdated}" "outdated file")" "$(plural "${outdated_steps}" step)"
  exit 1
fi
