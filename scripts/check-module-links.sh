#!/usr/bin/env bash
# R-011, R-027, R-031, R-035, R-175, R-177, R-180: a module is reached only through its public entry
# Fits: any
# layout: workspace
# per-file: *.java *.rs
# shellcheck source-path=SCRIPTDIR
#
# Modules are found from the folders, never from a list: every folder under
# components/, apps/ and infra/, and kernel/; in Java the same names in the
# package path; in a browser app every folder under src/features/ and src/shared/.
# Test files are not judged.
#
# Rust (arch/links-rust.sh):
#   R-027  a component names another one only in adapters/secondary/**/gateway/,
#          and only an item that one re-exports from a `gateway` module
#   R-031  an app names only a component's `<component>_config` and gateway items
#   R-175  the root of a crate with adapters/ declares no `pub mod`
#   R-011  a component holds core/{domain,application}, adapters/{primary,
#          secondary} and `<component>_config.rs`, and nothing else
#   R-021–R-024, R-032–R-035, R-028: the layer and purity rules of ast-grep/rules/
#   R-177  kernel/ and infra/ depend on no component, and each crate of infra/
#          and each module of kernel/ no other kernel module uses has two users
# Java (arch/links-java.sh), what one file shows; ArchUnit judges the rest:
#   R-027, R-031  the uses of another component, on both ends
#   R-032–R-035   the purity of core/
# React (arch/links-react.sh), every browser app, with its dependency-cruiser:
#   R-180  app → features → shared; a feature is reached through its index.ts and
#          knows no other one; model/ is pure; the folder set
#   R-177  each entry of src/shared/ but api/ has two users
# Every language:
#   R-177  no source folder is named utils, common or helpers
#
# A glob re-export of a gateway names no item, so nobody may use what it holds.
#
# With file arguments (`qa.sh --file`) only the links and the purity of those
# files are judged, the Rust ones in the workspace that holds the first of them;
# the folders, the users and the browser app belong to the whole run.
#
# Old code passes at the count of metrics/module-links.baseline (arch/lib.sh).
# Needs: ast-grep, jq; cargo in a Rust workspace; dependency-cruiser in a browser
# app (or the program DEPCRUISE names).
# Usage: scripts/check-module-links.sh [file ...]
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ $# -gt 0 ] && [ -z "${APP_DIR:-}" ]; then
  checked_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
  for file in "$@"; do
    case "${file#"${checked_root}"/}" in
    *.java) APP_DIR=. ;;
    apps/*.rs | components/*.rs | infra/*.rs | kernel/*.rs) APP_DIR=. && break ;;
    */apps/*.rs | */components/*.rs | */infra/*.rs | */kernel/*.rs)
      APP_DIR="$(sed -E 's#/(apps|components|infra|kernel)/.*##' <<<"${file#"${checked_root}"/}")"
      break
      ;;
    esac
  done
  [ -n "${APP_DIR:-}" ] || exit 0
fi
. "${script_dir}/arch/lib.sh"
. "${script_dir}/arch/links.sh"
. "${script_dir}/arch/links-rust.sh"
. "${script_dir}/arch/links-java.sh"
. "${script_dir}/arch/links-react.sh"

[ $# -eq 0 ] || PARTIAL=1

rust_links "$@"
java_links "$@"
react_links "$@"
banned_folders "$@"
finish module-links
