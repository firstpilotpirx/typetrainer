#!/usr/bin/env bash
# R-168: a browser bundle over its size limit, or a limit more than 10 % over the bundle
# Fits: typescript
#
# check-bundle-size.sh — R-168: every entry of `.size-limit.json` stays under its
# `limit`, and the limit follows the bundle down (a ratchet).
#
# The `size` script runs size-limit first and keeps its measurement:
#   "size": "size-limit --json > metrics/size-limit.json; scripts/check-bundle-size.sh"
# This script compares `metrics/size-limit.json` (size-limit's `--json` output:
# name and size in bytes per entry) with each entry's `limit` and fails when
#   - the size is over the limit: it names both numbers;
#   - the limit is over the size plus 10 %: the bundle shrank, so it names the
#     lower limit to write (size + 10 %, rounded up to a whole kB).
# Limits read as size-limit reads them: `B`, `kB` (1000 B), `KiB` (1024 B), `MB`.
# An entry the report lacks has an empty size.
#
# Usage: scripts/check-bundle-size.sh
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly CONFIG=".size-limit.json"
readonly REPORT="metrics/size-limit.json"

[[ -f "${CONFIG}" ]] || {
  echo "[FAIL] R-168: ${CONFIG} is missing; give every bundle entry a limit"; exit 1
}
[[ -f "${REPORT}" ]] || {
  echo "[FAIL] R-168: ${REPORT} is missing; run size-limit --json > ${REPORT} first"; exit 1
}

entries_name_limit_size="$(jq -r --slurpfile report "${REPORT}" '
  def bytes: capture("^\\s*(?<n>[0-9.]+)\\s*(?<u>[A-Za-z]*)\\s*$") as $m
    | ($m.n | tonumber) * ({"": 1, "B": 1, "kB": 1000, "KB": 1000, "KiB": 1024, "MB": 1000000, "MiB": 1048576}[$m.u] // error("unknown unit " + $m.u));
  .[] | (.name // .path | tostring) as $name
    | [$name, (.limit | bytes | floor), (($report[0][] | select((.name // "") == $name) | .size) // "")] | @tsv
' "${CONFIG}")"

kb() { awk -v b="$1" 'BEGIN { printf "%.1f kB", b / 1000 }'; }

violations=0
while IFS=$'\t' read -r name limit size; do
  [[ -n "${name}" ]] || continue
  if [[ -z "${size}" ]]; then
    echo "[R-168] ${name}: no measurement in ${REPORT}"
    violations=$((violations + 1))
  elif ((size > limit)); then
    echo "[R-168] ${name}: $(kb "${size}") is over its limit $(kb "${limit}")"
    violations=$((violations + 1))
  else
    ceiling=$(((size * 11 / 10 + 999) / 1000 * 1000))
    if ((limit > ceiling)); then
      echo "[R-168] ${name}: limit $(kb "${limit}") is over $(kb "${size}") + 10 %; lower it to $((ceiling / 1000)) kB"
      violations=$((violations + 1))
    fi
  fi
done <<<"${entries_name_limit_size}"

if ((violations > 0)); then
  echo "[FAIL] R-168: ${violations} bundle size problem(s)"
  exit 1
fi
echo "[ OK ] R-168: every bundle is under its limit, and every limit within 10 % of its bundle"
