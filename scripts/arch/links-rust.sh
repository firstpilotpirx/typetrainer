#!/usr/bin/env bash
# R-027: the module links of a Rust workspace, read from its manifests and syntax trees
# Fits: rust
#
# Sourced by check-module-links.sh after lib.sh and links.sh.
# shellcheck source-path=SCRIPTDIR
#
# Functions:
#   rust_links [file ...]  records every broken link of the workspace, or of the
#                          given files
#   rust_link_rules <names>
#                          the rules of the run: the paths a link can hide in
#                          (`use` trees, paths in code and types, paths in the
#                          arguments of a macro), then `pub use` and the modules
#                          of a crate root
#   rust_matches <rules> <path ...>
#                          the matches as JSON; the status of ast-grep only says
#                          that a rule matched, so the output is read
#   rust_judge <crates> <files>
#                          one line per broken link, split by the unit separator:
#                          module, title, file, line or `name:` of a manifest
#                          entry, source line, its marked part, advice
#   rust_judged <file ...> the files as the workspace names them, without tests
#                          and files outside it
#
# `cargo metadata` names the crates and their path dependencies; one ast-grep run
# lists every path that opens with the name of a component or the kernel, and
# breaches of the layer rules; rust_judge joins the two.

RUST_RULES="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/ast-grep/rules"
RUST_LAYER_RULES=(core-purity kernel-purity layer-application-inward layer-domain-sink
  layer-primary-no-secondary layer-secondary-no-primary)
RUST_PARTS=(core/domain core/application adapters/primary adapters/secondary)

rust_crates() {
  (cd "${APP}" && cargo metadata --no-deps --offline --format-version 1) |
    jq --arg app "$(cd "${APP}" && pwd -P)/" '
      def ident: gsub("-"; "_");
      [.packages[] | (.manifest_path | rtrimstr("/Cargo.toml") | ltrimstr($app)) as $dir | {
        dir: $dir,
        name,
        kind: ({components: "component", apps: "app", infra: "infra", kernel: "kernel"}[$dir | split("/")[0]] // "other"),
        ident: (first(.targets[] | select(.kind | any(test("lib|proc-macro"))) | .name) // .name | ident),
        uses: [.dependencies[] | select(.path != null and .kind != "dev")
          | {dir: (.path | ltrimstr($app)), name: (.rename // .name), ident: (.rename // .name | ident)}]
      }]'
}

rust_link_rules() {
  local names="$1" rule
  cat <<RULES
id: link-use
language: rust
severity: error
message: a use of a module
rule:
  kind: use_declaration
  regex: "(^|[^A-Za-z0-9_])(${names})([^A-Za-z0-9_]|$)"
---
id: link-path
language: rust
severity: error
message: a path into a module
rule:
  any:
    - kind: scoped_identifier
    - kind: scoped_type_identifier
  regex: "^(::)?(${names})::"
  not:
    any:
      - inside:
          kind: scoped_identifier
      - inside:
          kind: scoped_type_identifier
      - inside:
          kind: use_declaration
          stopBy: end
---
id: link-macro
language: rust
severity: error
message: a path in the arguments of a macro
rule:
  kind: identifier
  regex: "^(${names})$"
  inside:
    kind: token_tree
---
id: link-export
language: rust
severity: error
message: an item of a crate root
files: ["**/src/lib.rs"]
rule:
  kind: use_declaration
  has:
    kind: visibility_modifier
    regex: "^pub$"
---
id: link-module
language: rust
severity: error
message: a module of a crate root
files: ["**/src/lib.rs"]
rule:
  kind: mod_item
  inside:
    kind: source_file
---
id: link-kernel
language: rust
severity: error
message: a path inside the kernel
files: ["**/kernel/src/**"]
rule:
  any:
    - kind: use_declaration
    - kind: scoped_identifier
    - kind: scoped_type_identifier
  regex: "(^|[^A-Za-z0-9_])(crate|super)::"
RULES
  for rule in "${RUST_LAYER_RULES[@]}"; do
    printf -- '---\n'
    cat "${RUST_RULES}/${rule}.yml"
  done
}

rust_matches() {
  local rules="$1" errors status=0
  shift
  errors="$(mktemp "${TMPDIR:-/tmp}/module-links.XXXXXX")"
  (cd "${APP}" && ast-grep scan --inline-rules "${rules}" --json=stream --globs '!**/*_test.rs' \
    --no-ignore hidden --no-ignore dot --no-ignore exclude --no-ignore global --no-ignore parent --no-ignore vcs \
    "$@" 2>"${errors}") || status=$?
  if [ "${status}" -gt 1 ]; then
    cat "${errors}" >&2
  fi
  rm -f "${errors}"
  [ "${status}" -le 1 ]
}

rust_judge() {
  jq -rs --argjson crates "$1" --arg judged "$2" --arg prefix "$(relative "${APP}/")" --arg bold "${BOLD}" --arg off "${OFF}" "${RUST_JUDGE}"
}

IFS= read -r -d '' RUST_JUDGE <<'JQ' || true
def trimmed: sub("^\\s+"; "") | sub("\\s+$"; "");
def flat: gsub("//[^\n]*"; " ") | gsub("\\s+"; " ") | gsub(" ?:: ?"; "::") | trimmed;
def branches:
  reduce split("")[] as $c ({depth: 0, text: "", all: []};
    if $c == "," and .depth == 0 then .all += [.text] | .text = ""
    else .text += $c | .depth += (if $c == "{" then 1 elif $c == "}" then -1 else 0 end) end)
  | .all + [.text] | map(trimmed) | map(select(. != ""));
def leaves($head):
  index("{") as $open
  | if $open == null then $head + . else . as $tree | .[$open + 1:rindex("}")] | branches[] | leaves($head + $tree[:$open]) end;
def imports:
  flat | sub("^pub ?(\\([^)]*\\))? ?"; "") | sub("^use "; "") | sub(";$"; "") | leaves("")
  | split(" as ") as $parts
  | ($parts[0] | trimmed | ltrimstr("::") | split("::")) as $path
  | (if ($path | length) > 2 and $path[-1] == "self" then $path[:-1] else $path end) as $path
  | {path: $path, name: ($parts[1] // $path[-1] | trimmed)};
def paths:
  if .ruleId == "link-macro" then
    .lines[.range.start.column:] | split("\n")[0] | [match("^[A-Za-z0-9_]+(::[A-Za-z0-9_]+)+").string] | map({path: split("::")})[]
  elif (.text | test("^(pub|use)\\b")) then .text | imports
  else .text | flat | ltrimstr("::") | sub("::<.*"; "") | sub("<.*"; "") | {path: split("::")} end;
def at($name):
  (.lines | split("\n")) as $lines
  | (first(range($lines | length) | select($lines[.] | test("\\b" + $name + "\\b"))) // 0) as $row
  | {file, line: (.range.start.line + $row + 1), source: ($lines[$row] | trimmed)};
def strong: $bold + . + $off;
def owner($file): first($crates[] | select(.dir as $dir | $file | startswith($dir + "/")));
def title_of: if .kind == "app" then "the app " + (.name | strong) elif .kind == "component" then .name | strong else .dir | strong end;
def subject: if .kind == "component" or .kind == "app" then .name else .dir end;
def users_title($subject; $users):
  ($subject | strong) + (if $users == [] then " has no user" else " has one user: " + ($users[0].name | strong) end);
def users_advice($users): if $users == [] then "delete it" else "move it to " + $prefix + $users[0].dir end;

[.[] | select(.ruleId != null)] as $matches
| ($judged | split("\n") | map(select(. != ""))) as $files
| ([$matches[] | select(.ruleId == "link-export") | .file as $file | (.text | imports)
    | select(.path[0] as $first | ["crate", "self"] | index($first)).path |= .[1:]
    | . + {crate: (owner($file).dir)}]) as $exports
| def entries($callee; $kinds):
    ($callee.ident + "_config") as $config
    | [$exports[] | select(.crate == $callee.dir)
        | select((.path[0] == $config and ($kinds | index("config") != null))
            or (.path | index("gateway") != null and index("secondary") == null))
        | .name] | map(select(. != "*")) | unique;
  def callee($from; $ident):
    (first($from.uses[] | select(.ident == $ident) | .dir) // first($crates[] | select(.ident == $ident) | .dir)) as $dir
    | first($crates[] | select(.dir == $dir));
  def named($callee; $names): $names | map($callee.ident + "::" + .) | join(", ");

  [$matches[] | select(.ruleId | IN("link-use", "link-path", "link-macro")) | . as $match
    | owner($match.file) as $from | select($from != null)
    | paths | .path as $path
    | callee($from; $path[0]) as $callee | select($callee != null and $callee.dir != $from.dir)
    | {match: $match, from: $from, callee: $callee, path: $path, item: ($path[1] // "self")}] as $links

  | def reach:
      .callee as $callee | .path as $path | .from as $from | .item as $item
      | (.match | at($item | if . == "*" or . == "self" then $callee.ident else . end)) as $place
      | ($path[1:] | join("::")) as $rest
      | ($place + {subject: ($from | subject), mark: (if $place.source | contains($rest) then $rest else $item end)}) as $break
      | if $from.kind == "app" then
          entries($callee; ["config", "gateway"]) as $names
          | select($names | index($item) == null)
          | $break + {title: (($from | title_of) + " reaches inside " + ($callee.name | strong)),
              advice: (if $names == [] then $callee.name + " opens nothing yet: re-export its " + $callee.ident + "_config or its gateway"
                else "use only its module config and its gateway: " + named($callee; $names) end)}
        else
          entries($callee; ["gateway"]) as $names
          | if $names | index($item) == null then
              $break + {title: (($from | title_of) + " reaches inside " + ($callee.name | strong)),
                advice: (if $names == [] then $callee.name + " has no gateway yet: add adapters/primary/<feature>/gateway/ and re-export it"
                  else "call " + $callee.name + " only through its gateway: " + named($callee; $names) end)}
            elif $place.file | test("/src/adapters/secondary/(.*/)?gateway(/|\\.rs$)") then empty
            else
              $break + {title: (($from | title_of) + " calls " + ($callee.name | strong) + " outside its gateway client"),
                advice: "move the call to adapters/secondary/<feature>/gateway/ behind a port of core::application"}
            end
        end;
  def layer:
    owner(.file) as $from | select($from != null)
    | {
        "layer-primary-no-secondary": ["a primary adapter imports a secondary one",
          "take the port from core::application, wire it in " + $from.ident + "_config.rs"],
        "layer-secondary-no-primary": ["a secondary adapter imports a primary one",
          "move what both need to core::application, join the two in " + $from.ident + "_config.rs"],
        "layer-domain-sink": ["the domain uses the application or an adapter", "let the application or the adapter use the domain type"],
        "layer-application-inward": ["the application uses an adapter", "declare a port in core::application and let the adapter implement it"],
        "kernel-purity": ["the kernel uses more than plain types", "move it to a crate under infra/, or to the component that uses it"],
        "core-purity": [(.text
            | if test("std::fs") then "the core reads a file" elif test("std::net") then "the core opens a connection"
              elif test("std::process") then "the core starts a process" elif test("std::env") then "the core reads the environment"
              else "the core uses a framework, a driver, a logger or serde" end),
          "move it to adapters/secondary behind a port"]
      }[.ruleId] as [$title, $advice] | select($title != null)
    | (.text | [match("(std::(fs|net|process|env)|adapters::(primary|secondary)|application|adapters)(::[a-z0-9_]+)*").string][0] // "") as $mark
    | at($mark | split("::")[-1] | if . == "" then "use" else . end)
      + {subject: ($from | subject), title: $title, mark: $mark, advice: $advice};
  def opened:
    select(.ruleId == "link-module" and (.text | test("^pub mod "))) | owner(.file) as $crate
    | select($crate.layered)
    | (.text | capture("^pub mod (?<name>\\w+)").name) as $name
    | at($name) + {subject: ($crate | subject), title: (($crate | title_of) + " opens its module " + ($name | strong)), mark: "pub mod",
        advice: ("write mod " + $name + "; and re-export only the gateway and the module config")};

  def shared:
    ($crates[] | select(.kind == "infra" or .kind == "kernel") | . as $part | .uses[] | . as $use
      | first($crates[] | select(.dir == $use.dir and .kind == "component")) as $component
      | {file: ($part.dir + "/Cargo.toml"), line: ("name:" + $use.name), source: "", mark: "", subject: ($part | subject),
          title: (($part | title_of) + " knows the component " + ($component.name | strong)),
          advice: ("let " + $component.name + " use " + $part.dir + ", or move the code to " + $prefix + $component.dir)}),
    ($crates[] | select(.kind == "infra") | . as $part
      | [$crates[] | select(.dir != $part.dir and any(.uses[]; .dir == $part.dir))] as $users
      | select($users | length < 2)
      | {file: ($part.dir + "/Cargo.toml"), line: "", source: "", mark: "", subject: $part.dir,
          title: users_title($part.dir; $users), advice: users_advice($users)}),
    (first($crates[] | select(.kind == "kernel")) as $kernel
      | [$matches[] | select(.ruleId == "link-kernel") | .file as $file | paths
          | {file: $file, module: first(.path[] | select(IN("crate", "super", "self") | not))}] as $inner
      | ([$exports[] | select(.crate == $kernel.dir) | {key: .name, value: .path[0]}] | from_entries) as $aliases
      | $matches[] | select(.ruleId == "link-module" and owner(.file).dir == $kernel.dir)
      | . as $match | (.text | capture("mod (?<name>\\w+)").name) as $module
      | ($kernel.dir + "/src/" + $module) as $home
      | select(any($inner[]; .module == $module and .file != $home + ".rs" and (.file | startswith($home + "/") | not)) | not)
      | [$links[] | select(.callee.dir == $kernel.dir and ($aliases[.item] // .item) == $module) | .from] | unique as $users
      | select($users | length < 2)
      | ($match | at($module)) + {subject: ("kernel/" + $module), mark: "",
          title: users_title("kernel/" + $module; $users), advice: users_advice($users)});

  [($links[] | select(.callee.kind == "component" and (.from.kind == "component" or .from.kind == "app")) | reach),
   ($matches[] | layer),
   ($matches[] | opened),
   (if $files == [] then shared else empty end)]
| map(select(.file as $file | $files == [] or ($files | index($file)) != null))
| unique_by([.file, .line, .title])[]
| [.subject, .title, .file, (.line | tostring), .source, .mark, .advice] | join("\u001f")
JQ

rust_component_folders() {
  local crates="$1" name dir ident part entry base
  while IFS=$'\t' read -r name dir ident; do
    for part in "${RUST_PARTS[@]}"; do
      if [ -z "$(find "${APP}/${dir}/src/${part}" -name '*.rs' -print -quit 2>/dev/null)" ]; then
        broken "${name}" "$(bold "${name}") has no ${part}" "$(relative "${APP}/${dir}/src")" "" "" \
          "add it: every component holds core/{domain,application} and adapters/{primary,secondary}"
      fi
    done
    while IFS= read -r entry; do
      base="${entry#"${APP}/${dir}/src/"}"
      case "${base}" in
      lib.rs | "${ident}_config.rs" | *_test.rs | core | core.rs | core/mod.rs | core/domain | core/domain.rs | \
        core/application | core/application.rs | adapters | adapters.rs | adapters/mod.rs | adapters/primary | \
        adapters/primary.rs | adapters/secondary | adapters/secondary.rs) ;;
      *)
        base="${base%.rs}"
        broken "${name}" "$(bold "${name}") holds a part of its own: ${RED}${base}${OFF}" "$(relative "${entry}")" "" "" \
          "move it into core/ or adapters/; beside them only ${ident}_config.rs stands"
        ;;
      esac
    done < <(
      cd "${APP}/${dir}/src" 2>/dev/null || exit 0
      for entry in * core/* adapters/*; do
        if [ -d "${entry}" ] || { [ -f "${entry}" ] && [ "${entry%.rs}" != "${entry}" ]; }; then
          printf '%s\n' "${APP}/${dir}/src/${entry}"
        fi
      done
    )
  done < <(jq -r '.[] | select(.kind == "component") | [.name, .dir, .ident] | @tsv' <<<"${crates}")
}

rust_judged() {
  local file folder root
  root="$(cd "${APP}" && pwd -P)"
  for file in "$@"; do
    case "${file}" in *_test.rs | */tests/*) continue ;; *.rs) ;; *) continue ;; esac
    folder="$(cd "$(dirname "${file}")" && pwd -P)" || continue
    case "${folder}/" in "${root}"/*/src/*) printf '%s\n' "${folder#"${root}/"}/$(basename "${file}")" ;; esac
  done
}

rust_links() {
  local crates names judged="" matches rule tool dir scanned=() layered="" records
  [ -f "${APP}/Cargo.toml" ] || return 0
  [ -n "$(find "${APP}/components" "${APP}/apps" "${APP}/infra" "${APP}/kernel" -maxdepth 2 -name Cargo.toml -print -quit 2>/dev/null)" ] || return 0
  if [ $# -gt 0 ]; then
    judged="$(rust_judged "$@")"
    [ -n "${judged}" ] || return 0
  fi
  for tool in cargo ast-grep jq; do
    command -v "${tool}" >/dev/null || {
      printf 'check-module-links: %s is not installed (tech-matrix-rust.md names its version)\n' "${tool}" >&2
      exit 1
    }
  done
  for rule in "${RUST_LAYER_RULES[@]}"; do
    [ -f "${RUST_RULES}/${rule}.yml" ] || {
      printf 'check-module-links: ast-grep/rules/%s.yml is missing; copy it from the template\n' "${rule}" >&2
      exit 1
    }
  done

  crates="$(rust_crates)" || {
    printf 'check-module-links: cargo metadata cannot read the workspace %s\n' "$(relative "${APP}")" >&2
    exit 1
  }
  while IFS= read -r dir; do
    [ ! -d "${APP}/${dir}/src/adapters" ] || layered="${layered}${dir}"$'\n'
    if [ -z "${judged}" ]; then
      [ ! -d "${APP}/${dir}/src" ] || scanned+=("${dir}/src")
    elif [ -f "${APP}/${dir}/src/lib.rs" ] && ! grep -qxF "${dir}/src/lib.rs" <<<"${judged}"; then
      scanned+=("${dir}/src/lib.rs")
    fi
  done < <(jq -r '.[].dir' <<<"${crates}")
  while IFS= read -r dir; do
    [ -z "${dir}" ] || scanned+=("${dir}")
  done <<<"${judged}"
  [ ${#scanned[@]} -gt 0 ] || return 0
  crates="$(jq -c --arg layered "${layered}" '($layered | split("\n")) as $all | map(.layered = (.dir as $dir | $all | index($dir) != null))' <<<"${crates}")"
  names="$(jq -r '. as $crates | [.[] | select(.kind == "component" or .kind == "kernel") | .dir as $dir
    | .ident, ($crates[].uses[] | select(.dir == $dir) | .ident)] | unique | join("|")' <<<"${crates}")"

  matches="$(rust_matches "$(rust_link_rules "${names:-kernel}")" "${scanned[@]}")" || exit 1
  records="$(rust_judge "${crates}" "${judged}" <<<"${matches}")" || exit 1
  link_records "${APP}" <<<"${records}"
  [ -n "${judged}" ] || rust_component_folders "${crates}"
}
