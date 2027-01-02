# typetrainer task recipes. `just --list` shows them all.

set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments

app := "app/app"
e2e := "app/e2e"
page := "frontend/frontend"
page_e2e := "frontend/e2e"
nextest_version := "0.9.152"

# Pinned check tools; `_require` names the install command of one that is missing or at another version.
rca_version := "0.0.25"
deny_version := "0.20.2"
machete_version := "0.9.2"
geiger_version := "0.14.0"
semver_version := "0.51.0"
llvm_cov_version := "0.9.1"
modules_version := "0.28.0"
typos_version := "1.51.1"
shellcheck_version := "0.11.0"
jscpd_version := "5.4.2"
ast_grep_version := "0.51.3"
taplo_version := "0.10.0"
cargo_sort_version := "2.1.5"
gitleaks_version := "8.30.1"
trufflehog_version := "3.100.1"
# The pinned version under its own name, when it stands beside another one.
trufflehog := `command -v trufflehog-3.100.1 || echo trufflehog`
editorconfig_version := "4.0.2"

# Stops a cucumber run that hangs for 5 minutes; macOS has no `timeout`.
limit := "perl -e 'alarm 300; exec @ARGV' --"

# List the recipes.
default:
    @just --list

# Run every check: each stage of scripts/qa.sh; its flags go after it, such as `just check --fix`.
check *flags:
    scripts/qa.sh "$@"

# Build the page into frontend/frontend/dist.
page: _page-packages
    pnpm --dir {{ page }} run build

# Build the page, then the release program with the page inside.
build: page
    cargo build --release --manifest-path {{ app }}/Cargo.toml --workspace

# Release the version of this commit of main and move the permanent run to it; `kit release` runs it.
release:
    scripts/release.sh

# Run every unit, integration, slice and component test of the program.
test: _require-cargo-nextest
    cd {{ app }} && cargo nextest run --workspace --no-tests=pass
    {{ limit }} cargo test --workspace --manifest-path {{ app }}/Cargo.toml --test cucumber_integration

# Run the tests whose name holds a text, or one slice or component scenario: `just test-one "scenario: Speed"`.
test-one name: _require-cargo-nextest
    #!/usr/bin/env bash
    set -euo pipefail
    name="$1"
    if [[ "${name}" != scenario:* ]]; then
      cd {{ app }}
      exec cargo nextest run --workspace "${name}"
    fi
    scenario="${name#scenario:}"
    scenario="${scenario# }"
    if ! grep -rqE "^ *Scenario( Outline)?: ${scenario}\$" --include='*.feature' {{ app }}/components; then
      echo "no slice or component scenario is named '${scenario}'" >&2
      exit 1
    fi
    {{ limit }} cargo test --workspace --manifest-path {{ app }}/Cargo.toml --test cucumber_integration -- --name "^${scenario}\$"

# Run the end-to-end scenarios on the release program; one of them: `just e2e --name "First start"`.
e2e *flags: build
    SUT_BIN="$PWD/{{ app }}/target/release/typetrainer" {{ limit }} cargo test --manifest-path {{ e2e }}/Cargo.toml --test cucumber_e2e -- "$@"

# Run the unit tests of the page; one file: `just page-test src/app/banner.test.tsx`.
page-test *files: _page-packages
    pnpm --dir {{ page }} exec vitest run "$@"

# Run the browser tests on the release program; one file or name: `just page-e2e tests/typing.spec.ts -g "New text"`.
page-e2e *flags: build _browser
    SUT_BIN="$PWD/{{ app }}/target/release/typetrainer" pnpm --dir {{ page_e2e }} exec playwright test --project=behavior "$@"

# Compare the built screens with the agreed pictures; needs the program `kit` of agent-kit and macOS.
page-design *flags: build _browser
    SUT_BIN="$PWD/{{ app }}/target/release/typetrainer" pnpm --dir {{ page_e2e }} exec playwright test --project=design "$@"

# Write the description of the calls from the code to api/openapi.yaml.
openapi:
    cargo run --quiet --manifest-path {{ app }}/Cargo.toml --bin openapi -- api/openapi.yaml

# Look for secrets in the files of the repository.
secrets: (_require "gitleaks version" gitleaks_version "go install github.com/zricethezav/gitleaks/v8@v" + gitleaks_version)
    gitleaks dir --redact --no-banner --verbose .

# Look for secrets in the whole history.
secrets-history: (_require trufflehog + " --version" trufflehog_version "unpack trufflehog_" + trufflehog_version + "_<os>_<arch>.tar.gz of its GitHub release to ~/.local/bin")
    {{ trufflehog }} git file://. --results=verified,unverified,unknown --fail --no-update

# Check the layout of every text file against .editorconfig.
editorconfig: (_require "editorconfig-checker --version" editorconfig_version "go install github.com/editorconfig-checker/editorconfig-checker/v4/cmd/editorconfig-checker@v" + editorconfig_version)
    editorconfig-checker

# Lint both Rust workspaces; every finding is an error.
lint:
    for workspace in {{ app }} {{ e2e }}; do (cd "$workspace" && cargo clippy --workspace --all-targets --all-features -- -D warnings); done

# Build the documentation of the crates; every warning is an error.
doc:
    cd {{ app }} && RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Compare the complexity of every Rust function with metrics/cyclomatic.tsv.
complexity: (_require "rust-code-analysis-cli --version" rca_version "cargo install rust-code-analysis-cli --version " + rca_version + " --locked")
    scripts/check-complexity-ratchet.sh

# Find dependencies no crate uses.
machete: (_require "cargo machete --version" machete_version "cargo install cargo-machete --version " + machete_version + " --locked")
    cargo machete {{ app }} {{ e2e }}

# Every entry point forbids unsafe code; the end-to-end crate has none, and its crate roots forbid it too.
unsafe-count: (_require "cargo geiger --version" geiger_version "cargo install cargo-geiger --version " + geiger_version + " --locked")
    #!/usr/bin/env bash
    set -euo pipefail
    report="$(cargo geiger --forbid-only --manifest-path "$PWD/{{ app }}/apps/typetrainer/Cargo.toml" 2>/dev/null)"
    for name in typetrainer typing launcher; do
      grep -qE "^:\) [│├└─ ]*$name " <<<"$report" || { echo "$name does not forbid unsafe code in every entry point"; exit 1; }
    done

# Find a broken public interface in a published library crate; this repository publishes none.
semver: (_require "cargo semver-checks --version" semver_version "cargo install cargo-semver-checks --version " + semver_version + " --locked")
    #!/usr/bin/env bash
    set -euo pipefail
    published="$(cargo metadata --no-deps --format-version 1 --manifest-path {{ app }}/Cargo.toml | jq -r '.packages[] | select(.publish != []) | .name')"
    [ -n "$published" ] || { echo "no crate is published: no interface to compare"; exit 0; }
    cd {{ app }} && cargo semver-checks

# Find a cycle between the modules of a component.
modules: (_require "cargo modules --version" modules_version "cargo install cargo-modules --version " + modules_version + " --locked")
    #!/usr/bin/env bash
    set -euo pipefail
    links="$(mktemp)"
    trap 'rm -f "$links"' EXIT
    # WHY: `impl From<Request> for Value` counts as a link of the module of Value, though its file never
    # names Request; the file with the impl has the links of its own, so the two methods are left out.
    # Every other item is folded into its module.
    # shellcheck disable=SC2016 # the fields are those of awk
    fold='
      / "(mod|crate)" node$/ { modules[$2]; next }
      / "uses" edge$/ && $2 !~ /::(try_)?from$/ { from[++count] = $2; to[count] = $4 }
      function module(item) {
        while (!(item in modules) && sub(/::[^:]*$/, "", item)) { }
        return item
      }
      END {
        for (at = 1; at <= count; at++) {
          one = module(from[at]); other = module(to[at])
          if (one != other) print one, other
        }
      }'
    for dir in {{ app }}/components/*/; do
      package="$(basename "$dir")"
      cargo modules dependencies --manifest-path {{ app }}/Cargo.toml --package "$package" --lib \
        --no-externs --no-sysroot 2>/dev/null | awk -F'"' "$fold" >"$links"
      [ -s "$links" ] || { echo "$package: no links between modules were found"; exit 1; }
      cycle="$(tsort "$links" 2>&1 >/dev/null || true)"
      [ -z "$cycle" ] || { echo "$package has a module cycle:"; echo "$cycle"; exit 1; }
    done

# Check the spelling in code, comments and documents.
typos: (_require "typos --version" typos_version "cargo install typos-cli --version " + typos_version + " --locked")
    typos

# Check the shell scripts, the git hooks and the bash recipes of this file.
recipes: (_require "shellcheck --version" shellcheck_version "brew install shellcheck")
    #!/usr/bin/env bash
    set -euo pipefail
    shellcheck -x scripts/*.sh scripts/arch/*.sh scripts/lib/*.sh .githooks/*
    just --dump --dump-format json | jq -c '.recipes[] | select(.shebang) | {name, body: (.body | map(map(if type == "string" then . else "value" end) | join("")) | join("\n"))}' |
      while IFS= read -r recipe; do
        jq -r .body <<<"$recipe" | shellcheck --shell=bash - || { echo "in the recipe $(jq -r .name <<<"$recipe")"; exit 1; }
      done

# Find copied code.
dup: (_require "jscpd --version" jscpd_version "npm install --global jscpd@" + jscpd_version)
    jscpd --config .jscpd.json {{ app }}/apps {{ app }}/components {{ e2e }}/src {{ e2e }}/tests {{ page }}/src {{ page_e2e }}/tests

# Find bare numbers, tests that assert nothing, loose domain fields and loose input records.
magic: _require-ast-grep
    #!/usr/bin/env bash
    set -euo pipefail
    src=()
    code=()
    for crate in {{ app }}/apps/* {{ app }}/components/*; do
      src+=("$crate/src")
      code+=("$crate/src")
      [ ! -d "$crate/tests" ] || code+=("$crate/tests")
    done
    ast-grep scan --rule ast-grep/no-magic-numbers.yml --error "${src[@]}"
    ast-grep scan --rule ast-grep/test-without-assert.yml --error "${code[@]}"
    ast-grep scan --rule ast-grep/domain-primitive-field.yml --error "${src[@]}"
    ast-grep scan --rule ast-grep/serde-deny-unknown.yml --error "${src[@]}"

# Prove every structural rule on its examples, then scan the sources with them.
ast-grep: _require-ast-grep
    ast-grep test --config ast-grep/sgconfig.yml --skip-snapshot-tests
    ast-grep scan --config ast-grep/sgconfig.yml --error

# Check the layout of every TOML file and the key order of every Cargo.toml.
toml: (_require "taplo --version" taplo_version "cargo install taplo-cli --version " + taplo_version + " --locked") (_require "cargo sort --version" cargo_sort_version "cargo install cargo-sort --version " + cargo_sort_version + " --locked")
    git ls-files -z --cached --others --exclude-standard -- '*.toml' | xargs -0 taplo fmt --check
    for workspace in {{ app }} {{ e2e }}; do (cd "$workspace" && cargo sort --check --workspace); done

# Find wide or nullable columns in migrations; this repository has none.
sql-types:
    scripts/check-sql-types.sh

# Check advisories, licences, duplicate versions and sources of every crate.
deny: (_require "cargo deny --version" deny_version "cargo install cargo-deny --version " + deny_version + " --locked")
    for workspace in {{ app }} {{ e2e }}; do (cd "$workspace" && cargo deny check advisories licenses bans sources); done

# Run the tests of each crate with unsafe code under miri; every crate forbids it.
miri:
    #!/usr/bin/env bash
    set -euo pipefail
    git ls-files --cached --others --exclude-standard -- Cargo.toml '**/Cargo.toml' | sort | while read -r manifest; do
      grep -q '^\[package\]' "$manifest" || continue
      grep -rqE --include='*.rs' 'unsafe (\{|impl|fn)' "$(dirname "$manifest")/src" 2>/dev/null || continue
      cargo +nightly-2026-12-01 miri test --manifest-path "$manifest"
    done

# Measure the lines the tests of the program cover; under 80 percent fails.
coverage: (_require "cargo llvm-cov --version" llvm_cov_version "cargo install cargo-llvm-cov --version " + llvm_cov_version + " --locked")
    cd {{ app }} && cargo llvm-cov --workspace --fail-under-lines 80

# Check the layout of the page's files and of its browser tests.
page-format: _page-packages _page-e2e-packages
    pnpm --dir {{ page }} run format
    pnpm --dir {{ page_e2e }} run format

# Lint the page and its browser tests; every finding is an error.
page-lint: _page-packages _page-e2e-packages
    pnpm --dir {{ page }} run lint
    pnpm --dir {{ page_e2e }} run lint

# Check the types of the page and of its browser tests.
page-typecheck: _page-packages _page-e2e-packages
    pnpm --dir {{ page }} run typecheck
    pnpm --dir {{ page_e2e }} run typecheck

# Find unused files, exports and packages of the page.
page-unused: _page-packages
    pnpm --dir {{ page }} run unused

# Compare the versions of each package in every package.json.
page-versions: _page-packages
    pnpm --dir {{ page }} run versions

# Refuse a package whose licence limits who may use the program.
page-licences: _page-packages
    pnpm --dir {{ page }} run licences

# Look for known holes in the packages.
page-audit: _page-packages _page-e2e-packages
    pnpm --dir {{ page }} run audit
    pnpm --dir {{ page_e2e }} run audit

# Report the complexity of every function of the page.
page-complexity: _page-packages
    pnpm --dir {{ page }} run complexity

# Find import cycles and imports against the parts of the page.
page-modules: _page-packages
    pnpm --dir {{ page }} run modules

# Check every package.json against its schema.
page-package-schema: _page-packages
    pnpm --dir {{ page }} run package-schema

# Run the unit tests of the page and measure what they cover; under 90 percent fails.
page-coverage: _page-packages
    pnpm --dir {{ page }} run coverage

# Hold each file of the built page under its size limit.
page-size: page
    pnpm --dir {{ page }} run size

_browser: _page-e2e-packages
    pnpm --dir {{ page_e2e }} exec playwright install chromium

_page-packages: (_packages page)

_page-e2e-packages: (_packages page_e2e)

# Installs the packages of a folder when its lock file is newer than they are.
_packages folder:
    #!/usr/bin/env bash
    set -euo pipefail
    cd "{{ folder }}"
    [ node_modules/.modules.yaml -nt pnpm-lock.yaml ] && exit 0
    pnpm install --frozen-lockfile
    touch node_modules/.modules.yaml

_require-ast-grep: (_require "ast-grep --version" ast_grep_version "cargo install ast-grep --version " + ast_grep_version + " --locked")

_require-cargo-nextest: (_require "cargo nextest --version" nextest_version "cargo install cargo-nextest --version " + nextest_version + " --locked")

# Fails when a tool is missing or at another version; installs nothing.
_require tool version install:
    #!/usr/bin/env bash
    set -euo pipefail
    found="$({{ tool }} 2>&1 | tr '\n' ' ' || true)"
    if ! grep -qF "{{ version }}" <<<"$found"; then
      echo "{{ tool }}: found '${found:-nothing}', pinned {{ version }}; install: {{ install }}" >&2
      exit 1
    fi
