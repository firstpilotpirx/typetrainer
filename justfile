# typetrainer task recipes. `just --list` shows them all.

set shell := ["bash", "-euo", "pipefail", "-c"]
set positional-arguments := true

app := "app/app"
e2e := "app/e2e"
nextest_version := "0.9.152"

# Stops a cucumber run that hangs for 5 minutes; macOS has no `timeout`.
limit := "perl -e 'alarm 300; exec @ARGV' --"

# List the recipes.
default:
    @just --list

# Build the release program.
build:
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

# Write the description of the calls from the code to api/openapi.yaml.
openapi:
    cargo run --quiet --manifest-path {{app}}/Cargo.toml --bin openapi -- api/openapi.yaml

_require-cargo-nextest:
    @cargo nextest --version 2>/dev/null | grep -qF ' {{nextest_version}} ' || { echo "cargo-nextest {{nextest_version}} missing: cargo install cargo-nextest --version {{nextest_version}} --locked" >&2; exit 1; }
