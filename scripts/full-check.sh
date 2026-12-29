#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# R-121: the qa.sh stages in waves, the e2e wave last and alone
# Fits: rust
#
# full-check.sh — the same gate as `qa.sh`, run in waves to save time.
#
# Every stage of `lib/qa-stages.sh` runs, none twice, none skipped; only the
# timing differs from `qa.sh`. `cargo` locks a target directory, so each wave
# keeps one writer per target directory:
#
#   First   page packages, alone: every page stage reads what it installs.
#   Wave 1  the page stages that read no built program, and the stages that
#           compile nothing, in parallel:
#           format check, secrets, secrets-history, file-types, editorconfig,
#           complexity, machete, typos, recipes, dup, magic, ast-grep, toml,
#           sql-types, api, migrations, infra, docs, deny, architecture-guard,
#           module-links, module-size, architecture rules.
#   Then    api-chain, alone: it writes the generated files again for a moment,
#           which another stage must not read.
#   Wave 2  one chain on target/: lint → typecheck → doc → unsafe-count →
#           semver → modules → unit tests → ignored tests → miri → build,
#           in parallel with coverage (cargo-llvm-cov keeps its own target dir).
#   Wave 3  e2e tests, page size, page e2e and page design, one by one, after
#           every other wave, so nothing competes with them for CPU.
#
# The report prints in the stage order of `qa.sh`, whatever the run order.
# Flags are those of `qa.sh` but `--file`, which judges one file and has no
# waves.
#
# Every stage must sit in exactly one wave; a stage added to QA_STAGES and
# forgotten here fails the run instead of silently never running.
#
set -uo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}" || exit 2

export QA_SCRIPT_DIR="${script_dir}"
QA_RECORDS="${project_root}/.qa"

readonly WAVE_PACKAGES=("page packages")
readonly WAVE_ONE=("format check" secrets secrets-history file-types editorconfig complexity machete typos recipes dup magic ast-grep toml sql-types api migrations infra docs deny architecture-guard module-links module-size "architecture rules" "page format" "page lint" "page typecheck" "page unused" "page versions" "page licences" "page audit" "page complexity" "page modules" "page package-schema" "page coverage")
readonly WAVE_API=(api-chain)
readonly WAVE_TWO_CHAIN=(lint typecheck doc unsafe-count semver modules "unit tests" "ignored tests" miri build)
readonly WAVE_TWO_BESIDE=(coverage)
readonly WAVE_THREE=("e2e tests" "page size" "page e2e" "page design")

fix=0
clean=0
json=0
color=auto

usage() {
  cat <<'USAGE'
full-check.sh — run every qa.sh stage, in waves, the e2e wave last and alone.

Usage: scripts/full-check.sh [--fix] [--clean] [--json] [--no-color] [--help]

  --fix       auto-format and apply the fixes clippy can make, then check
  --clean     remove build caches first, so a stale artifact cannot pass
  --json      print one JSON object instead of the stage lines
  --no-color  plain output, no ANSI escapes
  --help      this text

Every stage runs on every run; exit 0 only if every stage passed; a WARN
counts as passed.
USAGE
}

while [ $# -gt 0 ]; do
  case "$1" in
  --fix)
    fix=1; shift
    ;;
  --clean)
    clean=1; shift
    ;;
  --json)
    json=1
    color=never; shift
    ;;
  --no-color)
    color=never; shift
    ;;
  --help | -h)
    usage; exit 0
    ;;
  *)
    printf 'full-check.sh: unknown argument: %s\n\n' "$1" >&2
    usage >&2; exit 2
    ;;
  esac
done

. "${script_dir}/lib/qa-color.sh"
qa_color_mode "${color}"
qa_color_palette "${QA_COLOR_MODE}"
. "${script_dir}/lib/qa-report.sh"
. "${script_dir}/lib/qa-stages.sh"
qa_workspaces || exit 2

waved=("${WAVE_PACKAGES[@]}" "${WAVE_ONE[@]}" "${WAVE_API[@]}" "${WAVE_TWO_CHAIN[@]}" "${WAVE_TWO_BESIDE[@]}" "${WAVE_THREE[@]}")
for stage in "${QA_STAGES[@]}"; do
  count=0
  for member in "${waved[@]}"; do [ "${member}" = "${stage}" ] && count=$((count + 1)); done
  if [ "${count}" -ne 1 ]; then
    printf 'full-check.sh: stage "%s" is in %s waves, must be in 1\n' "${stage}" "${count}" >&2
    exit 2
  fi
done
[ ${#waved[@]} -eq ${#QA_STAGES[@]} ] || {
  printf 'full-check.sh: a wave names an unknown stage\n' >&2; exit 2
}

rm -rf "${QA_RECORDS}"
mkdir -p "${QA_RECORDS}"
started=$(date +%s)
pids=()

await() {
  local pid
  for pid in ${pids+"${pids[@]}"}; do wait "${pid}" || true; done
  pids=()
}

[ "${json}" = 1 ] || printf '%s%sfull-check%s %s%s%s\n\n' "${BOLD}" "${CYAN}" "${OFF}" "${DIM}" "${project_root}" "${OFF}"

if [ "${clean}" = 1 ]; then
  qa_clean >/dev/null 2>&1 || {
    printf 'full-check.sh: --clean failed\n' >&2; exit 1
  }
fi

if [ "${fix}" = 1 ]; then
  if ! output="$(qa_fix 2>&1)"; then
    qa_report_line FAIL "auto-fix" 0 "${output}"
    exit 1
  fi
fi

for stage in "${WAVE_PACKAGES[@]}"; do
  qa_run "${stage}"
done

for stage in "${WAVE_ONE[@]}"; do
  qa_run "${stage}" &
  pids+=("$!")
done
await

for stage in "${WAVE_API[@]}"; do
  qa_run "${stage}"
done

(
  for stage in "${WAVE_TWO_CHAIN[@]}"; do qa_run "${stage}"; done
) &
pids+=("$!")
for stage in "${WAVE_TWO_BESIDE[@]}"; do
  qa_run "${stage}" &
  pids+=("$!")
done
await

for stage in "${WAVE_THREE[@]}"; do
  qa_run "${stage}"
done

qa_summary "${json}" "${started}"
