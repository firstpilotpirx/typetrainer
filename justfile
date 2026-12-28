# typetrainer task recipes. `just --list` shows them all.

set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments := true

app := "app/app"
e2e := "app/e2e"
page := "frontend/frontend"
page_e2e := "frontend/e2e"
nextest_version := "0.9.152"

# Stops a cucumber run that hangs for 5 minutes; macOS has no `timeout`.
limit := "perl -e 'alarm 300; exec @ARGV' --"

# List the recipes.
default:
    @just --list

# Build the page into frontend/frontend/dist.
page: _page-packages
    pnpm --dir {{page}} run build

# Build the page, then the release program with the page inside.
build: page
    cargo build --release --manifest-path {{app}}/Cargo.toml --workspace

# Run every unit, integration, slice and component test of the program.
test: _require-cargo-nextest
    cd {{app}} && cargo nextest run --workspace --no-tests=pass
    {{limit}} cargo test --workspace --manifest-path {{app}}/Cargo.toml --test cucumber_integration

# Run the tests whose name holds a text, or one slice or component scenario: `just test-one "scenario: Speed"`.
test-one name: _require-cargo-nextest
    #!/usr/bin/env bash
    set -euo pipefail
    name="$1"
    if [[ "${name}" != scenario:* ]]; then
      cd {{app}}
      exec cargo nextest run --workspace "${name}"
    fi
    scenario="${name#scenario:}"
    scenario="${scenario# }"
    if ! grep -rqE "^ *Scenario( Outline)?: ${scenario}\$" --include='*.feature' {{app}}/components; then
      echo "no slice or component scenario is named '${scenario}'" >&2
      exit 1
    fi
    {{limit}} cargo test --workspace --manifest-path {{app}}/Cargo.toml --test cucumber_integration -- --name "^${scenario}\$"

# Run the end-to-end scenarios on the release program; one of them: `just e2e --name "First start"`.
e2e *flags: build
    SUT_BIN="$PWD/{{app}}/target/release/typetrainer" {{limit}} cargo test --manifest-path {{e2e}}/Cargo.toml --test cucumber_e2e -- "$@"

# Run the unit tests of the page; one file: `just page-test src/app/banner.test.tsx`.
page-test *files: _page-packages
    pnpm --dir {{page}} exec vitest run "$@"

# Run the browser tests on the release program; one file or name: `just page-e2e tests/typing.spec.ts -g "New text"`.
page-e2e *flags: build _browser
    SUT_BIN="$PWD/{{app}}/target/release/typetrainer" pnpm --dir {{page_e2e}} exec playwright test --project=behavior "$@"

# Compare the built screens with the agreed pictures; needs the program `kit` of agent-kit and macOS.
page-design *flags: build _browser
    SUT_BIN="$PWD/{{app}}/target/release/typetrainer" pnpm --dir {{page_e2e}} exec playwright test --project=design "$@"

# Write the description of the calls from the code to api/openapi.yaml.
openapi:
    cargo run --quiet --manifest-path {{app}}/Cargo.toml --bin openapi -- api/openapi.yaml

_browser:
    pnpm --dir {{page_e2e}} install --frozen-lockfile
    pnpm --dir {{page_e2e}} exec playwright install chromium

_page-packages:
    pnpm --dir {{page}} install --frozen-lockfile

_require-cargo-nextest:
    @cargo nextest --version 2>/dev/null | grep -qF ' {{nextest_version}} ' || { echo "cargo-nextest {{nextest_version}} missing: cargo install cargo-nextest --version {{nextest_version}} --locked" >&2; exit 1; }
