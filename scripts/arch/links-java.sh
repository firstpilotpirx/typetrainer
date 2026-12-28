#!/usr/bin/env bash
# R-027: the links and the purity a Java file shows by itself
# Fits: java
#
# Sourced by check-module-links.sh after lib.sh and links.sh. ArchUnit judges the
# whole project from its classes; this part needs no build, so it answers right
# after an edit.
# shellcheck source-path=SCRIPTDIR
#
# Functions:
#   java_links [file ...]  records every broken link of the project, or of the
#                          given files; sources under src/<a test set>/ left out
#   java_files [file ...]  those files, NUL after each, from the root of the tree
#   java_judge             one record per broken link (link_records of links.sh)
#
# A component is the folder before core/{domain,application} or
# adapters/{primary,secondary}, in the path of a file as in an import. Any other
# file outside kernel/ and infra/ belongs to an app.

JAVA_RULES=(rules/java-core-purity links/java-component-import)

java_files() {
  local file base
  if [ $# -eq 0 ]; then
    project_sources '*.java'
    return 0
  fi
  base="$(cd "${ROOT}" && pwd -P)"
  for file in "$@"; do
    case "${file}" in *.java) ;; *) continue ;; esac
    file="$(cd "$(dirname "${file}")" && pwd -P)/$(basename "${file}")"
    case "${file}" in "${base}"/*) printf '%s\0' "${file#"${base}"/}" ;; esac
  done
}

java_judge() {
  jq -rs --arg bold "${BOLD}" --arg off "${OFF}" "${JAVA_JUDGE}"
}

IFS= read -r -d '' JAVA_JUDGE <<'JQ' || true
def strong: $bold + . + $off;
def place: .lines as $lines | {file, line: (.range.start.line + 1), source: ($lines | split("\n")[0] | gsub("^\\s+|\\s+$"; ""))};
def target: (.text | gsub("\\s+"; " ") | sub("^import (static )?"; "") | sub(";$"; ""));
def own: .file | sub("^.*/java/"; "")
  | (capture("(^|/)(?<name>[^/]+)/(core/(domain|application)|adapters/(primary|secondary))/") // {name: null})
    + {shared: (capture("(^|/)(?<part>kernel|infra/[^/]+)/").part // null),
       client: test("/adapters/secondary/([^/]+/)*gateway/")};

def impure:
  target as $name
  | place + {
      subject: (own.name // "core"),
      mark: $name,
      advice: "move it to adapters/secondary behind a port",
      title: ("the core " + (
        $name
        | if test("^java\\.(nio\\.file|io)\\.") then "reads a file"
          elif test("^javax?\\.(net|nio\\.channels)\\.") then "opens a connection"
          elif test("^(java\\.lang\\.|ProcessBuilder|ProcessHandle|Runtime)") then "starts a process"
          elif test("^(javax?\\.sql|org\\.(hibernate|jooq|postgresql))\\.") then "uses a database"
          else "uses a framework, a driver or a logger" end))};

def crossing:
  target as $path | own as $own | place as $place
  | ($path | capture("^(?<base>.*\\.)(?<name>[a-z0-9_]+)\\.(?<part>core\\.(domain|application)|adapters\\.(primary|secondary))\\.(?<rest>.*)$")) as $callee
  | select($callee.name != $own.name)
  | ($callee.part == "adapters.primary" and ($callee.rest | test("(^|\\.)gateway\\."))) as $gateway
  | ($callee.base + $callee.name) as $root
  | ($root + ".adapters.primary.<feature>.gateway") as $entry
  | ($callee.name | strong) as $name
  | $place + {mark: ($path | ltrimstr($root + "."))}
  + if $own.name != null then
      {subject: $own.name}
      + if $gateway and $own.client then empty
        elif $gateway then
          {title: (($own.name | strong) + " calls " + $name + " outside its gateway client"),
            advice: "move the call to adapters/secondary/<feature>/gateway/ behind a port of core/application"}
        else
          {title: (($own.name | strong) + " reaches inside " + $name),
            advice: ("call " + $callee.name + " only through its gateway: " + $entry)}
        end
    elif $own.shared != null then
      {subject: $own.shared, title: (($own.shared | strong) + " knows the component " + $name),
        advice: ("let " + $callee.name + " use " + $own.shared + ", or move the code into " + $callee.name)}
    elif $gateway then empty
    else
      {subject: "an app", title: ("an app reaches inside " + $name),
        advice: ("use only its module config and its gateway: " + $root + ".*Config, " + $entry)}
    end;

[.[] | if .ruleId == "java-core-purity" then impure else crossing end]
| unique_by([.file, .line, .title])[]
| [.subject, .title, .file, (.line | tostring), .source, .mark, .advice] | join("\u001f")
JQ

java_links() {
  local list matches records
  list="$(mktemp "${TMPDIR:-/tmp}/module-links.XXXXXX")"
  java_files "$@" >"${list}"
  if [ ! -s "${list}" ]; then
    rm -f "${list}"
    return 0
  fi
  matches="$(link_matches "${JAVA_RULES[@]}" <"${list}")" || exit 1
  rm -f "${list}"
  records="$(java_judge <<<"${matches}")" || exit 1
  link_records "${ROOT}" <<<"${records}"
}
