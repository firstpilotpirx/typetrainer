#!/usr/bin/env bash
# R-093: where the service workspace and the end-to-end workspace of a repository are
# Fits: rust
#
# workspaces.sh — the one place that knows both workspace layouts:
#
#   root    `Cargo.toml`, `apps/` or `components/` in the repository root, the
#           end-to-end tests in `e2e-test/`
#   nested  `{service}/{service}/Cargo.toml`, the end-to-end tests in
#           `{service}/e2e/`
#
# A repository with no `Cargo.toml` within three folder levels is read as the
# root layout. Any other one fails, naming its candidates: a check that guessed
# would pass on an empty folder.
#
# A project with an unusual layout writes its two folders below, relative to the
# repository root, after the dash: `${APP_WORKSPACE-services/core}`. An
# environment variable of the same name wins, an empty one included, which is how
# the fixture run switches the project's values off. Neither is ever exported.
#
# Functions, sourced with or without `set -e`:
#   app_workspace <root>  prints the service workspace relative to <root>, "."
#                         for the root itself; fails with a message on stderr
#                         when it cannot be told
#   app_workspace_path <root>
#                         the same folder with <root> in front
#   e2e_workspace <root>  prints the end-to-end workspace relative to <root>,
#                         which may not exist; fails when app_workspace does
#   workspaces_relative <path>
#                         the path with no leading `./` and no trailing `/`
#   workspaces_manifests <root>
#                         every folder with a `Cargo.toml` within three levels,
#                         hidden folders, target/ and node_modules/ left out
#
# Usage: scripts/lib/workspaces.sh app|e2e|all
#   `all` prints the service workspace, then the end-to-end one when it holds a
#   `Cargo.toml`, one per line.

APP_WORKSPACE="${APP_WORKSPACE-}"
E2E_DIR="${E2E_DIR-}"

workspaces_relative() {
  local path="$1"
  while [ "${path}" != "${path#./}" ]; do path="${path#./}"; done
  while [ "${path}" != "${path%/}" ]; do path="${path%/}"; done
  printf '%s\n' "${path:-.}"
}

workspaces_manifests() {
  local root="$1" manifest
  find "${root}" -mindepth 1 -maxdepth 4 \
    \( -name '.*' -o -name target -o -name node_modules \) -prune \
    -o -type f -name Cargo.toml -print | LC_ALL=C sort |
    while IFS= read -r manifest; do
      manifest="${manifest#"${root}"/}"
      printf '%s\n' "${manifest%/Cargo.toml}"
    done
}

app_workspace() {
  local root="${1%/}" folder name nested="" count=0 candidates
  if [ -n "${APP_WORKSPACE}" ]; then
    if [ ! -d "${root}/${APP_WORKSPACE}" ]; then
      printf 'workspaces.sh: APP_WORKSPACE names %s, which is not a folder of the repository\n' "${APP_WORKSPACE}" >&2
      return 1
    fi
    workspaces_relative "${APP_WORKSPACE}"
    return 0
  fi
  if [ -f "${root}/Cargo.toml" ] || [ -d "${root}/apps" ] || [ -d "${root}/components" ]; then
    printf '.\n'
    return 0
  fi
  for folder in "${root}"/*/; do
    name="$(basename "${folder}")"
    if [ -f "${folder}${name}/Cargo.toml" ]; then
      nested="${name}/${name}"
      count=$((count + 1))
    fi
  done
  if [ "${count}" -eq 1 ]; then
    printf '%s\n' "${nested}"
    return 0
  fi
  candidates="$(workspaces_manifests "${root}")"
  if [ -z "${candidates}" ]; then
    printf '.\n'
    return 0
  fi
  printf 'workspaces.sh: cannot tell the service workspace; set APP_WORKSPACE at the top of scripts/lib/workspaces.sh to one of:\n%s\n' \
    "${candidates}" >&2
  return 1
}

app_workspace_path() {
  local root="${1%/}" app
  app="$(app_workspace "${root}")" || return 1
  if [ "${app}" = . ]; then printf '%s\n' "${root}"; else printf '%s/%s\n' "${root}" "${app}"; fi
}

e2e_workspace() {
  local app
  if [ -n "${E2E_DIR}" ]; then
    workspaces_relative "${E2E_DIR}"
    return 0
  fi
  app="$(app_workspace "$1")" || return 1
  case "${app}" in
  */*) printf '%s/e2e\n' "${app%/*}" ;;
  *) printf 'e2e-test\n' ;;
  esac
}

if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
  set -euo pipefail
  project_root="${QA_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"
  case "${1:-}" in
  app) app_workspace "${project_root}" ;;
  e2e) e2e_workspace "${project_root}" ;;
  all)
    app_workspace "${project_root}"
    e2e="$(e2e_workspace "${project_root}")"
    if [ -f "${project_root}/${e2e}/Cargo.toml" ]; then
      printf '%s\n' "${e2e}"
    fi
    ;;
  *)
    printf 'usage: workspaces.sh app|e2e|all\n' >&2
    exit 2
    ;;
  esac
fi
