#!/usr/bin/env bash
# R-091, R-092, R-094, R-095, R-153, R-155, R-160, R-161, R-162, R-164, R-166, R-171, R-172, R-174, R-181: the Rust gate's stages, their commands and the summary
# Fits: rust
#
# qa-stages.sh — the one list of stages `qa.sh` and `full-check.sh` share.
#
# Sourced only. `qa.sh` runs the stages one after another; `full-check.sh`
# runs the same stages in waves. Neither may add, drop or reorder a stage on
# its own: both read QA_STAGES from here, so the two can never disagree.
#
# Stage order is `architecture-rust.md` § QA script stages, with the project's
# own `check-*.sh` scripts as the architecture-rules stage before the tests
# (`quality.md` stage 8). Every stage always runs: no flag skips one (R-095).
#
# The libtest targets (unit tests and plain `tests/*.rs` integration tests) run
# under cargo-nextest, whose `.config/nextest.toml` gives every test a 5-minute
# hang limit and keeps the cucumber targets out with its `default-filter`.
# Nextest runs no doctests, so `cargo test --doc` runs them; the cucumber
# targets (`harness = false`, which nextest cannot run) run under `cargo test`
# inside a 300-second perl alarm, the same hang limit (macOS has no `timeout`).
#
# The cargo commands run in the service workspace; the format check, the
# typecheck, `--clean` and `--fix` run in the end-to-end workspace too, when it
# has a Cargo.toml (R-093). workspaces.sh finds both, from the project root:
#   APP_WORKSPACE  the service workspace
#   E2E_DIR        the end-to-end workspace, run alone and last
#
# shellcheck source-path=SCRIPTDIR
#
# QA_STAGES is the order every report prints in; the static-analysis recipes
# are the ones `tech-matrix-rust.md` § Static Analysis Stack names. The `magic`
# recipe runs every ast-grep rule of the stack: no-magic-numbers (R-082),
# test-without-assert (R-156), domain-primitive-field (R-160) and
# serde-deny-unknown (R-162). `sql-types` runs `check-sql-types.sh` (R-161).
# `ast-grep` tests and runs the structural rule set (R-164); `toml`, `doc` and
# `miri` check the Cargo files, the docs and the crates with `unsafe` (R-166).
# `api`, `migrations`, `infra` and `docs` run `validate-file-types.sh <stage>`
# (R-171, R-172, R-174): each validator runs only on a file type the project has.
# The four architecture checks have stages of their own: `architecture-guard`
# (R-181), `module-links` (R-027, R-175, R-177, R-180), `module-size` (R-178) and
# `api-chain` (R-179), which rewrites the generated files for a moment, so no
# other stage may run beside it. Exit 3 of `module-size` is a warning: WARN counts
# as passed; exit 3 of any other stage is a failure.
#
# The page (frontend/) adds its own stages: `page packages` installs the packages
# of both its workspaces and runs alone and first; each other `page <name>` stage
# is the recipe `page-<name>`. `page size`, `page e2e` and `page design` read the
# built program, so they run after `build`. `build` is the recipe, since a release
# build needs the built page. Spectral is a package of the page: `api` finds it there.
#
# Functions:
#   qa_workspaces       sets APP_WORKSPACE and E2E_DIR; false, with a message,
#                       when the service workspace cannot be told
#   qa_in_app           runs a command in the service workspace
#   qa_in_each          runs a command in the service workspace, then in the
#                       end-to-end one; stops at the first failure
#   qa_checks           every executable whole-repository check script next to
#                       qa.sh, but those with a stage of their own
#   qa_require_nextest  cargo-nextest at the stack's version, or a FAIL that
#                       names the install command
#   qa_hang_limit       runs a command, killed after QA_HANG_SECONDS
#   qa_has_lib          true when a crate of the workspace has a src/lib.rs
#   qa_unit             libtest targets under nextest (none yet is a pass),
#                       doctests when a library crate exists, then the
#                       cucumber integration target when the workspace has one
#   qa_ignored          every #[ignore] test; none is skipped, so zero is a pass
#   qa_has_tests        true when the workspace holds a test or a .feature file
#   qa_coverage         just coverage; a project with no test yet passes with a
#                       note, the 80 % floor applies from its first test
#   qa_stage <name>     runs one stage's command in the project root
#   qa_stage_dir <name> the folder that holds one stage's record
#   qa_run <name>       runs a stage and records its status (OK, WARN, FAIL),
#                       seconds and output
#   qa_clean            wipes every build cache, so a stale artifact cannot pass
#   qa_fix              auto-formats and applies the fixes clippy can make, by
#                       qa_fix_here in each workspace
#   qa_json_string      the text as a JSON string literal
#   qa_summary <json:0|1> <started>
#                       prints every stage and the final line; returns 0 only
#                       when every stage passed or only warned

. "$(dirname "${BASH_SOURCE[0]}")/workspaces.sh"

readonly QA_HANG_SECONDS=300
readonly QA_WARNING_STATUS=3
readonly QA_NEXTEST_VERSION="0.9.152"

readonly QA_PAGE="frontend/frontend"
readonly QA_PAGE_E2E="frontend/e2e"

QA_STAGES=(
  "page packages"
  "format check"
  "secrets"
  "secrets-history"
  "file-types"
  "editorconfig"
  "lint"
  "typecheck"
  "doc"
  "complexity"
  "machete"
  "unsafe-count"
  "semver"
  "modules"
  "typos"
  "recipes"
  "dup"
  "magic"
  "ast-grep"
  "toml"
  "sql-types"
  "api"
  "migrations"
  "infra"
  "docs"
  "deny"
  "architecture-guard"
  "module-links"
  "module-size"
  "api-chain"
  "architecture rules"
  "unit tests"
  "ignored tests"
  "miri"
  "e2e tests"
  "build"
  "coverage"
  "page format"
  "page lint"
  "page typecheck"
  "page unused"
  "page versions"
  "page licences"
  "page audit"
  "page complexity"
  "page modules"
  "page package-schema"
  "page coverage"
  "page size"
  "page e2e"
  "page design"
)

qa_workspaces() {
  local app e2e
  app="$(app_workspace "${PWD}")" || return 1
  e2e="$(e2e_workspace "${PWD}")" || return 1
  APP_WORKSPACE="${app}"
  E2E_DIR="${e2e}"
}

qa_in_app() {
  (cd "${APP_WORKSPACE}" && "$@")
}

qa_in_each() {
  qa_in_app "$@" || return 1
  if [ -f "${E2E_DIR}/Cargo.toml" ]; then (cd "${E2E_DIR}" && "$@"); fi
}

qa_checks() {
  local checker failed=0 ran=0
  for checker in "${QA_SCRIPT_DIR}"/check-*.sh; do
    [ -x "${checker}" ] || continue
    case "$(basename "${checker}" .sh)" in
    check-file-types | check-sql-types | check-migrations-append-only) continue ;;
    check-architecture-guard | check-module-links | check-module-size | check-api-chain | check-bundle-size) continue ;;
    esac
    ran=$((ran + 1))
    "${checker}" || failed=$((failed + 1))
  done
  if [ "${ran}" -eq 0 ]; then
    printf 'no scripts/check-*.sh found: the architecture-rules stage checks nothing\n'
    return 1
  fi
  [ "${failed}" -eq 0 ]
}

qa_require_nextest() {
  cargo nextest --version >/dev/null 2>&1 && return 0
  printf 'cargo-nextest %s missing: cargo install cargo-nextest --version %s --locked\n' \
    "${QA_NEXTEST_VERSION}" "${QA_NEXTEST_VERSION}"
  return 1
}

qa_hang_limit() {
  perl -e 'alarm shift; exec @ARGV or die "exec $ARGV[0]: $!\n"' -- "${QA_HANG_SECONDS}" "$@"
}

qa_has_lib() {
  [ -n "$(find . \( -path ./target -o -name .worktrees -o -path '*/.claude/worktrees' \) -prune -o -name lib.rs -path '*/src/*' -print -quit)" ]
}

qa_unit() {
  qa_require_nextest || return 1
  cargo nextest run --workspace --no-tests=pass || return 1
  if qa_has_lib; then
    cargo test --workspace --doc || return 1
  fi
  if [ -n "$(find . \( -path ./target -o -name .worktrees -o -path '*/.claude/worktrees' \) -prune -o -path "./${E2E_DIR#"${APP_WORKSPACE}"/}" -prune \
    -o -name cucumber_integration.rs -path '*/tests/*' -print -quit)" ]; then
    qa_hang_limit cargo test --workspace --test cucumber_integration
  fi
}

qa_ignored() {
  qa_require_nextest || return 1
  cargo nextest run --workspace --run-ignored only --no-tests=pass
}

qa_has_tests() {
  grep -rqE --include='*.rs' --exclude-dir={target,.worktrees,.claude} '#\[([a-z_]+::)?test\b' . ||
    [ -n "$(find . \( -name target -o -name .worktrees -o -path '*/.claude/worktrees' \) -prune -o -name '*.feature' -print -quit)" ]
}

qa_coverage() {
  if ! qa_has_tests; then
    printf 'no test yet: nothing to cover; the 80 %% floor applies from the first test\n'
    return 0
  fi
  just coverage
}

qa_stage() {
  qa_workspaces || return 1
  case "$1" in
  "format check") qa_in_each cargo fmt --all -- --check ;;
  secrets | secrets-history | editorconfig) just "$1" ;;
  "file-types") "${QA_SCRIPT_DIR}/check-file-types.sh" ;;
  "page packages") just _page-packages _page-e2e-packages ;;
  "page "*) just "page-${1#page }" ;;
  api) PATH="${PWD}/${QA_PAGE}/node_modules/.bin:${PATH}" "${QA_SCRIPT_DIR}/validate-file-types.sh" api ;;
  migrations | infra | docs) "${QA_SCRIPT_DIR}/validate-file-types.sh" "$1" ;;
  "lint") just lint ;;
  "typecheck") qa_in_each cargo check --workspace --all-targets ;;
  complexity | machete | unsafe-count | semver | modules | typos | recipes | dup | magic | ast-grep | toml | doc | miri | sql-types | deny)
    just "$1"
    ;;
  "coverage") qa_coverage ;;
  architecture-guard) "${QA_SCRIPT_DIR}/check-architecture-guard.sh" ;;
  module-links) "${QA_SCRIPT_DIR}/check-module-links.sh" ;;
  module-size) "${QA_SCRIPT_DIR}/check-module-size.sh" ;;
  api-chain) "${QA_SCRIPT_DIR}/check-api-chain.sh" ;;
  "architecture rules") qa_checks ;;
  "unit tests") qa_in_app qa_unit ;;
  "ignored tests") qa_in_app qa_ignored ;;
  "e2e tests") just e2e ;;
  "build") just build ;;
  *)
    printf 'qa-stages: unknown stage: %s\n' "$1"
    return 2
    ;;
  esac
}

qa_stage_dir() {
  printf '%s/%s' "${QA_RECORDS}" "$(printf '%s' "$1" | tr -c '[:alnum:]' '-')"
}

qa_run() {
  local name="$1" begin output rc dir status=FAIL
  begin=$(date +%s)
  output="$(qa_stage "${name}" 2>&1)" && rc=0 || rc=$?
  dir="$(qa_stage_dir "${name}")"
  mkdir -p "${dir}"
  case "${name}:${rc}" in
  *:0) status=OK ;;
  "module-size:${QA_WARNING_STATUS}") status=WARN ;;
  esac
  printf '%s' "${status}" >"${dir}/status"
  printf '%s' "$(($(date +%s) - begin))" >"${dir}/elapsed"
  printf '%s' "${output}" >"${dir}/output"
}

qa_clean() {
  qa_workspaces && qa_in_each cargo clean &&
    rm -rf "${QA_PAGE}/dist" "${QA_PAGE}/node_modules" "${QA_PAGE_E2E}/node_modules"
}

qa_fix_here() {
  cargo fmt --all &&
    cargo clippy --workspace --all-targets --fix --allow-dirty --allow-staged
}

qa_fix() {
  local package
  qa_workspaces && qa_in_each qa_fix_here && qa_stage "page packages" || return 1
  for package in "${QA_PAGE}" "${QA_PAGE_E2E}"; do
    pnpm --dir "${package}" run format:fix && pnpm --dir "${package}" exec eslint --fix . || return 1
  done
}

qa_json_string() {
  local text="$1"
  text="${text//\\/\\\\}"
  text="${text//\"/\\\"}"
  text="${text//$'\t'/\\t}"
  text="${text//$'\r'/\\r}"
  text="${text//$'\n'/\\n}"
  printf '"%s"' "$(printf '%s' "${text}" | LC_ALL=C tr -d '\000-\010\013\014\016-\037')"
}

qa_summary() {
  local json="$1" started="$2"
  local name dir status elapsed passed=0 failed=0 first=1 total
  local -a failures=()

  [ "${json}" = 1 ] && printf '{"stages":['
  for name in "${QA_STAGES[@]}"; do
    dir="$(qa_stage_dir "${name}")"
    if [ -f "${dir}/status" ]; then
      status="$(cat "${dir}/status")"
      elapsed="$(cat "${dir}/elapsed")"
    else
      status=FAIL
      elapsed=0
      mkdir -p "${dir}"
      printf 'stage did not run' >"${dir}/output"
    fi
    if [ "${status}" = OK ] || [ "${status}" = WARN ]; then
      passed=$((passed + 1))
    else
      failed=$((failed + 1))
      failures+=("${name}")
    fi
    if [ "${json}" = 1 ]; then
      [ "${first}" = 1 ] || printf ','
      first=0
      printf '{"name":%s,"status":"%s","seconds":%s' "$(qa_json_string "${name}")" "${status}" "${elapsed}"
      [ "${status}" = OK ] || printf ',"output":%s' "$(qa_json_string "$(cat "${dir}/output")")"
      printf '}'
    elif [ "${status}" = OK ]; then
      qa_report_line OK "${name}" "${elapsed}"
    elif [ "${status}" = WARN ]; then
      qa_report_line WARN "${name}" "${elapsed}" "$(cat "${dir}/output")"
    else
      qa_report_line FAIL "${name}" "${elapsed}" "$(cat "${dir}/output")" "${dir}/output"
    fi
  done

  total=$(($(date +%s) - started))
  if [ "${json}" = 1 ]; then
    printf '],"passed":%s,"failed":%s,"seconds":%s}\n' "${passed}" "${failed}" "${total}"
  elif [ "${failed}" -eq 0 ]; then
    printf '\n%s%sOK%s: %s stages passed (%ss total)\n' "${BOLD}" "${GREEN}" "${OFF}" "${passed}" "${total}"
  else
    printf '\n%s%sFAIL%s: %s passed, %s failed (%ss total)\n' "${BOLD}" "${RED}" "${OFF}" "${passed}" "${failed}" "${total}"
    printf '%s  failed: %s%s\n' "${DIM}" "${failures[*]}" "${OFF}"
  fi
  [ "${failed}" -eq 0 ]
}
