#!/usr/bin/env bash
# shellcheck source-path=SCRIPTDIR
# R-084: a tsconfig*.json without every strict flag of tech-matrix-typescript.md
# Fits: typescript
#
#
# check-strict-flags.sh — R-084: every TypeScript config turns on every strict
# flag the matrix names.
#
# `tsc` does not fail when a strict flag is taken out of `tsconfig.json`: the
# code just compiles under looser rules. This script reads every
# `tsconfig*.json` and fails naming each flag that is missing or not `true`.
#
# Flags it asks for (tech-matrix-typescript.md, design D1):
#   strict, noUncheckedIndexedAccess, exactOptionalPropertyTypes,
#   noImplicitOverride, noImplicitReturns, noFallthroughCasesInSwitch,
#   noPropertyAccessFromIndexSignature, noUnusedLocals, noUnusedParameters,
#   useUnknownInCatchVariables, verbatimModuleSyntax, isolatedModules
#
# A config is read as tsc reads it: comments and trailing commas are allowed,
# and a relative `extends` chain is followed (the child's value wins). A
# solution config (`"files": []` with `references`) compiles nothing, so it is
# skipped; each config it references is judged on its own. An `extends` that
# names a package is not followed: put the flags in the project's own config.
#
# per-file: tsconfig*.json
#
# Usage: scripts/check-strict-flags.sh [file ...]
#        default: every tsconfig*.json under the project root
#
# The node program READ_CONFIG takes one config as argv[1] and prints one
# missing flag per line, or `skip` for a solution config:
# shellcheck disable=SC2016
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly READ_CONFIG='
const fs = require("fs");
const path = require("path");
const FLAGS = [
  "strict", "noUncheckedIndexedAccess", "exactOptionalPropertyTypes",
  "noImplicitOverride", "noImplicitReturns", "noFallthroughCasesInSwitch",
  "noPropertyAccessFromIndexSignature", "noUnusedLocals", "noUnusedParameters",
  "useUnknownInCatchVariables", "verbatimModuleSyntax", "isolatedModules",
];
function stripJsonc(text) {
  let out = "";
  let i = 0;
  while (i < text.length) {
    const c = text[i];
    if (c === "\"") {
      let j = i + 1;
      while (j < text.length && text[j] !== "\"") j += text[j] === "\\" ? 2 : 1;
      out += text.slice(i, j + 1);
      i = j + 1;
    } else if (c === "/" && text[i + 1] === "/") {
      while (i < text.length && text[i] !== "\n") i += 1;
    } else if (c === "/" && text[i + 1] === "*") {
      const end = text.indexOf("*/", i + 2);
      i = end < 0 ? text.length : end + 2;
    } else {
      out += c;
      i += 1;
    }
  }
  return out.replace(/,(\s*[}\]])/g, "$1");
}
function load(file, seen) {
  if (seen.has(file)) throw new Error("extends cycle at " + file);
  seen.add(file);
  const config = JSON.parse(stripJsonc(fs.readFileSync(file, "utf8")));
  let options = {};
  const parents = [].concat(config.extends ?? []);
  for (const parent of parents) {
    if (!parent.startsWith(".")) continue;
    let target = path.resolve(path.dirname(file), parent);
    if (!fs.existsSync(target) && fs.existsSync(target + ".json")) target += ".json";
    options = { ...options, ...load(target, seen).options };
  }
  return { config, options: { ...options, ...(config.compilerOptions ?? {}) } };
}
const file = process.argv[1];
const { config, options } = load(path.resolve(file), new Set());
if (Array.isArray(config.files) && config.files.length === 0 && Array.isArray(config.references)) {
  console.log("skip");
} else {
  for (const flag of FLAGS) if (options[flag] !== true) console.log(flag);
}
'

judged() {
  case "$(basename "$1")" in
  tsconfig*.json) return 0 ;;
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
  done < <(find . \( -name .git -o -name .worktrees -o -path '*/.claude/worktrees' -o -name node_modules -o -name dist -o -name build \) -prune \
    -o -type f -name 'tsconfig*.json' -print | LC_ALL=C sort)
fi

if [ ${#files[@]} -eq 0 ]; then
  printf '[ OK ] R-084: no tsconfig*.json to check (vacuous)\n'
  exit 0
fi

command -v node >/dev/null 2>&1 || {
  printf '[FAIL] R-084: node is missing; it reads the configs\n' >&2; exit 1
}

violations=0
judged_count=0
for config in "${files[@]}"; do
  if ! missing="$(node -e "${READ_CONFIG}" "${config}" 2>&1)"; then
    printf '[R-084] %s: cannot read the config: %s\n' "${config}" "${missing}" >&2
    violations=$((violations + 1))
    continue
  fi
  [ "${missing}" != skip ] || continue
  judged_count=$((judged_count + 1))
  while IFS= read -r flag; do
    [ -n "${flag}" ] || continue
    printf '[R-084] %s: strict flag %s is missing or false\n' "${config}" "${flag}" >&2
    violations=$((violations + 1))
  done <<<"${missing}"
done

if [ "${violations}" -gt 0 ]; then
  printf '[FAIL] R-084: %s strict flag(s) missing\n' "${violations}" >&2
  exit 1
fi
printf '[ OK ] R-084: %s config(s) turn on every strict flag\n' "${judged_count}"
