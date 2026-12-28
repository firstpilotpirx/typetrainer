#!/usr/bin/env bash
# R-128: runs the gate on the file the agent just wrote
# Fits: any
#
#
# hook-post-write.sh — R-128: the gate runs on the file that was just written.
#
# Wired from `.claude/settings.json` as a `PostToolUse` hook on Write and Edit.
# The agent hands it the tool call as JSON on stdin; the one field that matters
# is `tool_input.file_path`.
#
# Exit codes are the hook protocol, not this repository's:
#   0  nothing to say
#   2  the write broke something — stderr goes back to the agent, which is the
#      entire point. Anything else would be a message to a log nobody reads.
#
# Deliberately quiet on everything else. A file outside the repository, a file
# no per-file check judges, a deleted file: none of those is a violation, and a
# hook that talks when it has nothing to say gets switched off.
#
set -uo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"

payload="$(cat)"

path="$(printf '%s' "${payload}" |
  sed -n 's/.*"file_path"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' |
  head -1)"

[ -n "${path}" ] || exit 0
[ -f "${path}" ] || exit 0

case "${path}" in
/*) ;;
*) path="${project_root}/${path}" ;;
esac

case "${path}" in
"${project_root}"/*) ;;
*) exit 0 ;;
esac

output="$("${script_dir}/qa.sh" --no-color --file "${path}" 2>&1)" && exit 0

printf '%s\n' "${output}" >&2
exit 2
