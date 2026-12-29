#!/usr/bin/env bash
# R-180: the links between the app part, the features and the shared part of a browser app
# Fits: typescript
#
# Sourced by check-module-links.sh after lib.sh and links.sh.
# shellcheck source-path=SCRIPTDIR
#
# Functions:
#   react_links [file ...] records every broken link of every browser app; with
#                          file arguments nothing, since a link needs the project
#   react_judge            one record per broken link (link_records of links.sh)
#                          from the JSON of dependency-cruiser
#   react_folders <app>    the folder set: src/{app,features,shared}, and in each
#                          feature index.ts, components/, model/, data/
#   react_cruiser <app>    the dependency-cruiser of the app or of a folder above it
#
# The rules are those of the app's own .dependency-cruiser.cjs
# (templates/dependency-cruiser/browser-app.cjs); a rule of the project's own is
# reported by its name and comment. DEPCRUISE names another dependency-cruiser
# program than the installed one.
#
# A part of the shared code is an entry right under src/shared/. Its users are the
# features and the app, also those that reach it through another shared part;
# src/shared/api/ is exempt (the generated schemas and the HTTP client).

react_judge() {
  jq -nr --arg bold "${BOLD}" --arg off "${OFF}" "${REACT_JUDGE}"
}

IFS= read -r -d '' REACT_JUDGE <<'JQ' || true
def strong: $bold + . + $off;
def feature: capture("^src/features/(?<name>[^/]+)/").name // null;
def part: capture("^(?<name>src/shared/[^/]+)").name // null;
def owner: feature // part // "app";
def home: if startswith("src/") then . elif . == "app" then "src/app" else "src/features/" + . end;
def titled: if . == "app" then "the app" else strong end;

input as $result
| $result
| (reduce .modules[] as $module ({}; .[$module.source] = [$module.dependencies[]? | {key: .resolved, value: .module}])) as $imports
| def specifier: .from as $from | .to as $to | first($imports[$from][]? | select(.key == $to) | .value) // $to;

  def worded:
    .rule.name as $rule | .from as $from | .to as $to
    | ($from | owner) as $caller | ($to | owner) as $callee
    | {subject: $caller, file: $from, line: ("import:" + specifier), mark: specifier}
    + if $rule == "feature-knows-no-feature" then
        {title: (($caller | strong) + " imports " + ($callee | strong)), advice: "join them in src/app/: a feature never imports another"}
      elif $rule == "feature-index-only" then
        {title: (($caller | titled) + " reaches inside " + ($callee | strong)), advice: ("use only its index: src/features/" + $callee + "/index.ts")}
      elif $rule == "app-features-shared" then
        {title: (($caller | strong) + " imports the app part"), advice: "import only downwards: app → features → shared"}
      elif $rule == "shared-knows-no-feature" then
        {title: (($caller | strong) + " knows the feature " + ($callee | strong)),
          advice: ("let " + $callee + " use " + $caller + ", or move the code to " + ($callee | home))}
      elif $rule == "model-is-pure" then
        {title: ("the model of " + ($caller | strong) + " uses " + (
            if $to | test("(^|node_modules/)react(-dom)?(/|$)") then "React"
            elif $to | test("/components/|[.]tsx$") then "a component" else "a request" end)),
          advice: "keep model/ plain TypeScript: move it to components/ or data/"}
      else
        {title: ("the rule " + ($rule | strong) + " is broken"),
          advice: (first($result.summary.ruleSetUsed.forbidden[]? | select(.name == $rule) | .comment) // ("see the rule " + $rule + " in .dependency-cruiser.cjs"))}
      end;

  def cycles:
    [$result.summary.violations[] | select(.rule.severity == "error" and .cycle != null)
      | [.cycle[] | if type == "object" then .name else . end]
      | index(min) as $first | .[$first:] + .[:$first]]
    | unique[]
    | . + .[:1] | {subject: (.[0] | owner), title: "a cycle of imports", file: .[0], mark: "",
        line: ("import:" + ({from: .[0], to: .[1]} | specifier)), advice: ("break it: " + join(" → "))};

  def counted:
    ([$result.modules[] | (.source | select(startswith("src/")) | owner) as $from | .dependencies[]?
      | (.resolved | select(startswith("src/shared/")) | part) as $to | select($from != $to) | {from: $from, to: $to}] | unique) as $edges
    | def reach: . as $set | ($set + [$edges[] | select(.to as $to | $set | index($to)) | .from | select(startswith("src/shared/"))] | unique)
        | if length == ($set | length) then . else reach end;
      [$result.modules[].source | part | select(. != null and . != "src/shared/api")] | unique[]
      | . as $part | ([$part] | reach) as $set
      | ([$edges[] | select(.to as $to | $set | index($to)) | .from | select(startswith("src/shared/") | not)] | unique) as $users
      | select($users | length < 2)
      | {subject: $part, file: $part, line: "", mark: "",
          title: (($part | strong) + (if $users == [] then " has no user" else " has one user: " + ($users[0] | strong) end)),
          advice: (if $users == [] then "delete it" else "move it to " + ($users[0] | home) end)};

  ([.summary.violations[] | select(.rule.severity == "error" and .cycle == null and .rule.name != "feature-parts") | worded]
    | unique_by([.file, .line, .title])[]),
  cycles,
  counted
| [.subject, .title, .file, .line, "", .mark, .advice] | join("\u001f")
JQ

react_cruiser() {
  local folder="$1"
  if [ -n "${DEPCRUISE:-}" ]; then
    printf '%s\n' "${DEPCRUISE}"
    return 0
  fi
  while :; do
    if [ -x "${folder}/node_modules/.bin/depcruise" ]; then
      printf '%s\n' "${folder}/node_modules/.bin/depcruise"
      return 0
    fi
    [ "${folder}" != "${ROOT}" ] && [ "${folder}" != / ] || return 1
    folder="$(dirname "${folder}")"
  done
}

react_folders() {
  local app="$1" entry feature name
  for entry in "${app}"/src/*/; do
    name="$(basename "${entry}")"
    case "${name}" in app | features | shared | test | tests | __tests__) continue ;; esac
    [ -n "$(find "${entry}" -type f \( -name '*.ts' -o -name '*.tsx' \) -print -quit)" ] || continue
    broken src "src/ holds a part of its own: ${RED}${name}${OFF}" "$(relative "${entry%/}")" "" "" \
      "move it into app/, features/ or shared/"
  done
  for feature in "${app}"/src/features/*/; do
    [ -d "${feature}" ] || continue
    name="$(basename "${feature}")"
    [ -f "${feature}index.ts" ] || broken "${name}" "$(bold "${name}") has no index.ts" "$(relative "${feature%/}")" "" "" \
      "add it: the index re-exports what the app part may use"
    for entry in "${feature}"*; do
      case "$(basename "${entry}")" in
      index.ts | components | model | data | test | tests | __tests__ | *.test.ts | *.test.tsx | *.spec.ts | *.spec.tsx) continue ;;
      esac
      broken "${name}" "$(bold "${name}") holds a part of its own: ${RED}$(basename "${entry}")${OFF}" "$(relative "${entry}")" "" "" \
        "move it into components/, model/ or data/; beside them only index.ts stands"
    done
  done
}

react_links() {
  local app cruiser records requests
  [ $# -eq 0 ] || return 0
  while IFS= read -r app; do
    [ -f "${app}/.dependency-cruiser.cjs" ] || {
      printf 'check-module-links: %s is a browser app with no import rules; copy templates/dependency-cruiser/browser-app.cjs to .dependency-cruiser.cjs\n' \
        "$(relative "${app}/package.json")" >&2
      exit 1
    }
    cruiser="$(react_cruiser "${app}")" || {
      printf 'check-module-links: dependency-cruiser is not installed for %s (tech-matrix-typescript.md names its version)\n' \
        "$(relative "${app}/package.json")" >&2
      exit 1
    }
    records="$(
      set -o pipefail
      cd "${app}" && { "${cruiser}" --config .dependency-cruiser.cjs --output-type json src || true; } | react_judge
    )" || {
      printf 'check-module-links: dependency-cruiser cannot read %s\n' "$(relative "${app}/src")" >&2
      exit 1
    }
    link_records "${app}" <<<"${records}"
    requests="$(project_sources '*.ts' | APP="${app}" ROOT="${ROOT}" perl -0ne '
        print if m{^\Q@{[substr("$ENV{APP}/", length("$ENV{ROOT}/"))]}\Esrc/features/[^/]+/model/}' |
      link_matches rules/ts-model-no-request | jq -r '
        [(.file | capture("/features/(?<name>[^/]+)/").name)] as [$name]
        | [$name, "the model of \($name) uses a request", .file, (.range.start.line + 1 | tostring),
            (.lines | split("\n")[0] | gsub("^\\s+|\\s+$"; "")), (.text | split("(")[0]),
            "keep model/ plain TypeScript: move it to components/ or data/"] | join("\u001f")')" || exit 1
    link_records "${ROOT}" <<<"${requests}"
    react_folders "${app}"
  done < <(browser_apps)
}
