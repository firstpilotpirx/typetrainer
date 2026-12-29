#!/usr/bin/env bash
# R-128: the commit hooks scan for secrets and check the message, no git hook runs the gate, the write hook checks one file
# Fits: any
#
#
# check-hooks-installed.sh — R-128: the gate runs at set moments, never from a
# git hook.
#
# The whole gate runs once per change, at its end. This asserts what the hooks
# do instead:
#
#   1. `core.hooksPath` points at the committed hooks directory. A repository
#      where it is unset runs `.git/hooks`, which a clone creates empty.
#   2. `pre-commit` and `commit-msg` exist and are executable. Git skips a
#      non-executable hook without a word.
#   3. `pre-commit` scans the staged changes for secrets (R-153), and
#      `commit-msg` refuses free text and accepts a Conventional Commit (R-154).
#   4. No file of the hooks directory calls `qa.sh` or `full-check.sh`. A
#      `pre-push` that does something else (git-lfs installs one) is allowed.
#   5. The single-file mode exists, because a trigger on every write is only
#      tolerable if what it triggers is fast.
#   6. The write trigger is wired to it: the file that was just written is the
#      cheapest moment to hear about a mistake, and `.claude/settings.json` is
#      where that wiring lives.
#
# The failure message names `scripts/install-hooks.sh` — a check that reports a
# problem without its one-command fix has only made the day worse.
#
# Vacuous: not a git repository → exit 0. Nothing can be installed into a
# checkout that is not one, and a tarball of the sources is not a violation.
#
# Usage: scripts/check-hooks-installed.sh
#
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
cd "${project_root}"

readonly HOOKS_DIR=".githooks"
readonly INSTALLER="scripts/install-hooks.sh"
readonly REQUIRED_HOOKS=("pre-commit" "commit-msg")
readonly AGENT_SETTINGS=".claude/settings.json"
readonly WRITE_HOOK="scripts/hook-post-write.sh"

violations=0
fail() {
  echo "[R-128] $*"
  violations=$((violations + 1))
}

without_comments() {
  sed -e 's/^[[:space:]]*#.*//' -e 's/[[:space:]]#.*//' "$1"
}

accepts_message() {
  local hook="$1" message="$2" file rc=0
  file="$(mktemp "${TMPDIR:-/tmp}/qa-commit-msg.XXXXXX")"
  printf '%s\n' "${message}" >"${file}"
  "${hook}" "${file}" >/dev/null 2>&1 || rc=1
  rm -f "${file}"
  return "${rc}"
}

if ! git rev-parse --git-dir >/dev/null 2>&1; then
  echo "[ OK ] R-128: not a git checkout, so there are no hooks to install (vacuous)"
  exit 0
fi

configured="$(git config --get core.hooksPath || true)"
if [ "${configured}" != "${HOOKS_DIR}" ]; then
  if [ -z "${configured}" ]; then
    fail "core.hooksPath is unset, so the commit hooks never run — install them with \`${INSTALLER}\`"
  else
    fail "core.hooksPath is \"${configured}\", not \"${HOOKS_DIR}\" — install the repository's own hooks with \`${INSTALLER}\`"
  fi
fi

for hook in "${REQUIRED_HOOKS[@]}"; do
  path="${HOOKS_DIR}/${hook}"

  if [ ! -f "${path}" ]; then
    fail "${path} is missing — copy it from the kit's githooks template"
    continue
  fi

  [ -x "${path}" ] ||
    fail "${path} is not executable, and git skips a hook it cannot run — \`${INSTALLER}\` fixes this"
done

for path in "${HOOKS_DIR}"/*; do
  [ -f "${path}" ] || continue
  code="$(without_comments "${path}")"
  if grep -qE '(qa|full-check)\.sh' <<<"${code}"; then
    fail "${path} runs the full gate; the gate runs once per change, not in a hook"
  fi
done

if [ -f "${HOOKS_DIR}/pre-commit" ]; then
  code="$(without_comments "${HOOKS_DIR}/pre-commit")"
  grep -qE 'gitleaks git([[:space:]].*)?[[:space:]]--staged' <<<"${code}" ||
    fail "${HOOKS_DIR}/pre-commit never scans the staged changes for secrets — it calls \`gitleaks git --staged\`"
fi

if [ -x "${HOOKS_DIR}/commit-msg" ]; then
  if accepts_message "${HOOKS_DIR}/commit-msg" "fix stuff"; then
    fail "${HOOKS_DIR}/commit-msg accepts the free-text subject \"fix stuff\""
  fi
  accepts_message "${HOOKS_DIR}/commit-msg" "fix(parser): keep the last line" ||
    fail "${HOOKS_DIR}/commit-msg refuses the Conventional Commit \"fix(parser): keep the last line\""
fi

grep -q -- '--file' scripts/qa.sh ||
  fail "scripts/qa.sh has no --file mode, so a trigger on every write has to run the whole gate"

if [ ! -f "${AGENT_SETTINGS}" ]; then
  fail "${AGENT_SETTINGS} is missing, so nothing runs the gate on a written file"
elif [ ! -x "${WRITE_HOOK}" ]; then
  fail "${WRITE_HOOK} is missing or not executable, so the write trigger has nothing to call"
else
  settings="$(tr -d ' \t\n' <"${AGENT_SETTINGS}")"

  case "${settings}" in
  *'"PostToolUse"'*) ;;
  *) fail "${AGENT_SETTINGS} registers no PostToolUse hook, so a written file is judged only by the gate at the end of the change" ;;
  esac

  case "${settings}" in
  *"hook-post-write.sh"*) ;;
  *) fail "${AGENT_SETTINGS} never invokes ${WRITE_HOOK}, so the write trigger runs something else" ;;
  esac

  for tool in Write Edit; do
    grep -q "\"matcher\":\"[^\"]*${tool}" <<<"${settings}" ||
      fail "${AGENT_SETTINGS} has no PostToolUse matcher covering ${tool}, so a file written that way is not checked"
  done
fi

if [ "${violations}" -gt 0 ]; then
  echo "[FAIL] R-128: ${violations} hook failure(s) — \`${INSTALLER}\` installs the git hooks"
  exit 1
fi

echo "[ OK ] R-128: hooks installed (${REQUIRED_HOOKS[*]}), write trigger wired, single-file mode available"
exit 0
