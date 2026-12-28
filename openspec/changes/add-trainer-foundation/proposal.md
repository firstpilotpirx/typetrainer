## Why

The repository holds only requirements. Every other change needs the same base first: a program that starts with one command, a page it serves, a place for settings, and local checks that prove the code. Without it each feature would invent its own base.

## What Changes

- One command starts the trainer: the program serves the page on this computer and prints its link; no Node.js is needed to run it.
- The page opens in the browser, works offline, and shows the program's name, its version and that the server answers.
- Settings are read from one YAML file outside the repository; a missing file means defaults, a wrong value is named in the error with the way to fix it.
- By default only this computer can open the page; a setting opens it to the local network.
- A second start finds the running server and prints its link instead of failing.
- The page's data types are generated from the program's API, so the two parts cannot drift apart.
- One local command runs every check of the Rust and React stacks: format, lint, architecture, secrets, licences, tests, build. No remote runner.
- The README explains install, run and test.

Current stage: idea. Target stage: PoC.
Scope: the empty program and page, settings, the API chain, the local checks, the README.
Acceptance bar: one command starts the built program and the page opens in a browser with the network off; the full local check passes; every check is shown to fail on a broken example.
Out of scope: typing tests, the journal, statistics, practice, the agent skill, installers for other systems.
Interface: web (a start page), CLI/TUI (the start command, its link and errors).

## Capabilities

### New Capabilities

- `trainer-server`: start with one command, serve the page, reuse a running server, who may open the page.
- `trainer-settings`: the settings file, its defaults and its errors.

## Impact

- New `app/app/` (Cargo workspace), `app/e2e/`, `frontend/frontend/` (React app), `frontend/e2e/`, `api/`, `scripts/`, `metrics/`, `justfile`.
- `README.md`, `AGENTS.md`: commands and layout as built.

## Kept apart

The user asked for a backlog of separate tasks, each usable on its own:

- `add-typing-test`: the first real feature; it needs a working base and its own screen design.
- `add-weak-spot-report`: reads recorded tests, which this change does not create.
- `add-practice`: needs weak spots first.
- `add-progress-and-agent-access`: needs the counting rules first.

## Settled points

- Settings live in `~/.config/typetrainer/config.yaml`; the journal will live in `~/.local/share/typetrainer/`. This change creates no journal.
- The page has one fixed default port, 4747, changeable in the settings, so a bookmark keeps working.

## Release

SemVer: MINOR — the first runnable version.
Target version: 0.1.0.
