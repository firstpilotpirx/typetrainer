# typetrainer — AI agent instructions

## Project rules

Engineering rules and skills are global (`~/.claude/`, installed from agent-kit). The rule index in
`~/.claude/rules/index.md` is always loaded; individual rules are lazy-loaded from `~/.claude/rules-custom/`
when their trigger fires.

### Tech Stack & Workflow

- **Primary language:** Rust for the program (server, commands, counting), TypeScript with React for the page.
  Use the `~/.claude/rules-custom/*-rust.md` variants for `app/` and the `*-typescript.md` ones for `frontend/`
  wherever a rule links to a per-language file.
- **Change workflow:** OpenSpec (`openspec/` directory, `opsx:*` commands/skills — `new`, `continue`, `apply`,
  `verify`, `archive`, etc.). All feature/change work goes through OpenSpec artifacts, not ad-hoc
  research/design/plan/implement docs.
- **Sources of truth, in order:** (1) the specification — the OpenSpec artifacts under `openspec/`;
  (2) `docs/product/requirements.md` for what no spec covers yet; (3) the code.
- **No glossary.** The project keeps no vocabulary document of any kind. A term that needs defining is defined
  in the spec that uses it; a name that needs deciding is decided in that capability's spec and design artifacts.

## What this project is

A local touch-typing trainer for one person on their own computer. It gives normal tests on real English words,
finds weak letters, letter combinations and words, and builds practice from them. One Rust program serves the page
and records every key press. On macOS the released version can run all the time (`typetrainer service on`); else the
user or an agent starts it on request. An agent reads the statistics through a command.
Requirements and settled decisions: `docs/product/requirements.md`.

Layout:

- `app/app/` — the Cargo workspace: `apps/typetrainer` (the binary: commands and wiring) and `components/`
  (hexagonal, `~/.claude/rules-custom/architecture-rust.md`). All counting rules live in a component's `core/`,
  never in the page.
- `app/e2e/` — end-to-end tests on the built binary.
- `frontend/frontend/` — the React page (`~/.claude/rules-custom/architecture-typescript.md`), built into the
  binary; `frontend/e2e/` — its browser tests.
- `api/openapi.yaml` — generated from the Rust code; the page's schemas are generated from it.
- `api-chain.tsv` — the commands that generate both; run them in order after an API change and commit the results.
- `scripts/`, `ast-grep/`, `metrics/`, `tests/gate_fixtures/` — the checks, their records and the examples that prove them.
- `skills/typetrainer/SKILL.md` — the agent skill that opens the trainer and reads the statistics.

**Product lifecycle stage:** Idea; the target of version 1 is MVP.

## Open source and private data

The repository is public. Nothing private ever enters it: not in files, commits, OpenSpec artifacts, tests,
fixtures, screenshots, logs or PR text.

- **Never commit:** a real typing journal, real results or statistics, a personal name or email, a home folder
  path, secrets, work data.
- The journal and settings live outside the repository; `.gitignore` refuses `*.jsonl` except made-up test fixtures.
- Fixtures, mocks and screenshots use invented numbers.
- Commits use the repository's local git identity (the account name and its GitHub no-reply address): check
  `git config user.email` in a new clone.
- `git config core.hooksPath .githooks` turns on the secret scan before a commit and the commit message check.
- Checks and builds run only on the developer's machine: no remote runner, no workflow files.

## Workflow — OpenSpec

Every feature, bug fix and behavior change runs through the stages below, in order. Changes without behavior change
(typos, formatting, renames, docs, dependency bumps) skip stages 1–3 and 6–7; they still go through a branch,
the checks, a PR and a merge.

| # | Stage | How | Done when |
| --- | --- | --- | --- |
| 1 | Explore (always) | `/opsx:explore` | the idea is clear and the scope settled; no files written |
| 2 | Propose | `/opsx:new`, then `/opsx:continue` per artifact (proposal → specs → design → tasks) | `kit proposal-lint <name>` and `openspec validate <name>` pass; the `plan-reviewer` agent answers `RESULT: PASS` |
| 3 | Approval | show the proposal to the user | the user approved it — **stop and wait**; no code before this |
| 4 | Branch | `kit branch <type>/<name>` (`feat`, `fix`, `chore`) | |
| 5 | Apply | `/opsx:apply`, test-first (§ TDD) | every task in `tasks.md` is checked; one commit per task group (`kit ship`) |
| 6 | Verify | `/opsx:verify`; then the `spec-test-reviewer` agent once, only for a change that is not small | no CRITICAL issues; for a reviewed change, `RESULT: PASS` |
| 7 | Archive | `/opsx:archive`, then commit | specs merged into `openspec/specs/`, change in `openspec/changes/archive/` |
| 8 | Full check | `kit verify` (§ How to verify a change) | passes on the final commit |
| 9 | Pull request | `kit pr` | the PR body lists the checks that ran |
| 10 | Manual run | the user, only for the areas `manual_run` in `.claude/kit.yaml` lists | the user confirmed it works |
| 11 | Merge | `kit land` | the change is on `main` and the main checkout is updated |
| 12 | Release | the release command of § Release, when `kit release-needed` names a version | tag `vX.Y.Z` and its release exist |

- Stages 4–12 are pre-authorized: commit, push, open the PR, squash-merge, tag and release without asking.
- Skills (agent-kit): `/create-change` files a change for later; `/proceed-change <name>` runs every stage, stopping
  only at the gates picked at start.

## TDD

Every behavior change in stage 5 is test-first (`tdd` skill):

1. **Red** — write the test for the new behavior and run only it; it fails because the behavior is missing.
2. **Green** — write the smallest code that makes it pass.
3. **Refactor** — clean up with the test green.

- `tasks.md` lists the Red task before the Green task for each behavior.
- A bug fix starts with a test that reproduces the bug.

## Gherkin

Slice, component and E2E tests of the program are Gherkin `.feature` files run by cucumber-rs, one per OpenSpec
capability and level: `app/app/components/<component>/tests/features/{slice,component}/` and
`app/e2e/tests/features/`. Unit and adapter integration tests are plain Rust; tests of the page are plain Vitest
and Playwright. Each `.feature` scenario matches a spec scenario by meaning (`~/.claude/rules-custom/gherkin.md`);
the design of each change names the test level of every scenario.

## How to verify a change

| When | Command |
| --- | --- |
| At TDD Red and Green, on the new test | `just test-one <name>` or `just test-one "scenario: <name>"` (program), `just e2e --name "<name>"` (built program), `just page-test <file>` and `just page-e2e <file>` (page) |
| Once per change, after the last task group | `just check` (`kit verify` in the background runs the level `kit checks-needed` names) |
| Before merge | `just check` |

`just --list` names every recipe; `just check` runs `scripts/qa.sh`.

No check after an edit or a task group beyond the tests `tdd` writes; the checks run once per change.

## Release

The version is `version` in `[workspace.package]` of `app/app/Cargo.toml` (SemVer, `~/.claude/rules-custom/semver.md`).

- Every change with behavior change states its bump and target version in the proposal and bumps the version in its
  last task group; `kit version-check <name>` checks both.
- A change without behavior change states "no release" and leaves the version alone.
- After `kit land`, when `kit release-needed` names a version, run `kit release`. It runs `just release`
  (`scripts/release.sh`) in a clean checkout of the released commit: build, tag, GitHub release, then the permanent run
  on this computer moves to the new version.
- A failed update of the permanent run does not fail the release: the previous version goes on running, and
  `typetrainer service status` tells why.
- Never replace the program of the permanent run in another way, and never turn it on or off unless the user asks.
