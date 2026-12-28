## 1. Workspaces and program shell

Files: `app/`, `rust-toolchain.toml`, `justfile`, `.gitignore`
Needs: none

- [x] 1.1 Create the workspaces `app/app/` (`apps/typetrainer`, `components/typing`, `components/launcher`) and `app/e2e/` with exact versions, version 0.1.0, and the recipes `build`, `test`, `test-one`, `e2e`
- [x] 1.2 Commit the group

## 2. Word list

Files: `app/app/components/typing/`, `scripts/`
Needs: 1

- [ ] 2.1 Write the bash and jq script that makes `words.txt` from `wordlist-english` 1.2.1; commit the list, SCOWL's copyright text and the source note
- [ ] 2.2 Red: test for "Built-in words"
- [ ] 2.3 Green: make "Built-in words" pass
- [ ] 2.4 Red: test for "Recent words are avoided"
- [ ] 2.5 Green: make "Recent words are avoided" pass
- [ ] 2.6 Red: test for "Too few other words"
- [ ] 2.7 Green: make "Too few other words" pass
- [ ] 2.8 Red: test for "Own list"
- [ ] 2.9 Green: make "Own list" pass
- [ ] 2.10 Red: test for "Missing or empty list"
- [ ] 2.11 Green: make "Missing or empty list" pass
- [ ] 2.12 Commit the group

## 3. Results

Files: `app/app/components/typing/`
Needs: 2

- [ ] 3.1 Red: test for "Speed"
- [ ] 3.2 Green: make "Speed" pass
- [ ] 3.3 Red: test for "A corrected mistake counts"
- [ ] 3.4 Green: make "A corrected mistake counts" pass
- [ ] 3.5 Red: test for "Even speed"
- [ ] 3.6 Green: make "Even speed" pass
- [ ] 3.7 Commit the group

## 4. Journal

Files: `app/app/components/typing/`
Needs: 3

- [ ] 4.1 Red: test for "Finished test"
- [ ] 4.2 Green: make "Finished test" pass
- [ ] 4.3 Red: test for "Restart"
- [ ] 4.4 Green: make "Restart" pass
- [ ] 4.5 Red: test for "Trainer stops for a moment"
- [ ] 4.6 Green: make "Trainer stops for a moment" pass
- [ ] 4.7 Red: test for "Broken last line"
- [ ] 4.8 Green: make "Broken last line" pass
- [ ] 4.9 Red: test for "Journal cannot be written"
- [ ] 4.10 Green: make "Journal cannot be written" pass
- [ ] 4.11 Commit the group

## 5. Settings

Files: `app/app/components/launcher/`
Needs: 1

- [ ] 5.1 Red: test for "Wrong value"
- [ ] 5.2 Green: make "Wrong value" pass
- [ ] 5.3 Red: test for "Unknown setting"
- [ ] 5.4 Green: make "Unknown setting" pass
- [ ] 5.5 Red: test for "Unreadable file"
- [ ] 5.6 Green: make "Unreadable file" pass
- [ ] 5.7 Commit the group

## 6. API and start command

Files: `app/app/`, `app/e2e/`, `api/`
Needs: 4, 5

- [ ] 6.1 Describe the calls of design § API in Rust and write `api/openapi.yaml` from the code
- [ ] 6.2 Red: test for "First start"
- [ ] 6.3 Green: make "First start" pass
- [ ] 6.4 Red: test for "Second start"
- [ ] 6.5 Green: make "Second start" pass
- [ ] 6.6 Red: test for "Another program holds the port"
- [ ] 6.7 Green: make "Another program holds the port" pass
- [ ] 6.8 Red: test for "Default"
- [ ] 6.9 Green: make "Default" pass
- [ ] 6.10 Red: test for "Opened to the network"
- [ ] 6.11 Green: make "Opened to the network" pass
- [ ] 6.12 Red: test for "A foreign site calls the trainer"
- [ ] 6.13 Green: make "A foreign site calls the trainer" pass
- [ ] 6.14 Red: test for "Interrupt"
- [ ] 6.15 Green: make "Interrupt" pass
- [ ] 6.16 Red: test for "No file"
- [ ] 6.17 Green: make "No file" pass
- [ ] 6.18 Red: test for "Changed port"
- [ ] 6.19 Green: make "Changed port" pass
- [ ] 6.20 Red: test for "Another file for one start"
- [ ] 6.21 Green: make "Another file for one start" pass
- [ ] 6.22 Red: test for "Other place"
- [ ] 6.23 Green: make "Other place" pass
- [ ] 6.24 Red: test for "Results are the same after a restart"
- [ ] 6.25 Green: make "Results are the same after a restart" pass
- [ ] 6.26 Commit the group

## 7. Page

Files: `frontend/frontend/`, `frontend/e2e/`, `api-chain.tsv`, `app/app/apps/typetrainer/`
Needs: 6

- [ ] 7.1 Create the React app and its browser tests, generate `shared/api/schemas.ts` from `api/openapi.yaml`, embed the built page and its fonts in the program
- [ ] 7.2 Build own tokens and components after the agreed mock, light and dark
- [ ] 7.3 Red: test for "Page opened"
- [ ] 7.4 Green: make "Page opened" pass
- [ ] 7.5 Red: test for "Right and wrong letters"
- [ ] 7.6 Green: make "Right and wrong letters" pass
- [ ] 7.7 Red: test for "Corrected letter"
- [ ] 7.8 Green: make "Corrected letter" pass
- [ ] 7.9 Red: test for "Clock waits for the first letter"
- [ ] 7.10 Green: make "Clock waits for the first letter" pass
- [ ] 7.11 Red: test for "Longer test"
- [ ] 7.12 Green: make "Longer test" pass
- [ ] 7.13 Red: test for "Time is over"
- [ ] 7.14 Green: make "Time is over" pass
- [ ] 7.15 Red: test for "New text"
- [ ] 7.16 Green: make "New text" pass
- [ ] 7.17 Red: test for "Early finish"
- [ ] 7.18 Green: make "Early finish" pass
- [ ] 7.19 Red: test for "Escape before typing"
- [ ] 7.20 Green: make "Escape before typing" pass
- [ ] 7.21 Red: test for "Keys outside a test"
- [ ] 7.22 Green: make "Keys outside a test" pass
- [ ] 7.23 Red: test for "Page closed during a test"
- [ ] 7.24 Green: make "Page closed during a test" pass
- [ ] 7.25 Red: test for "The trainer stopped while the page is open"
- [ ] 7.26 Green: make "The trainer stopped while the page is open" pass
- [ ] 7.27 Red: test for "The trainer is back"
- [ ] 7.28 Green: make "The trainer is back" pass
- [ ] 7.29 Red: test for "No network"
- [ ] 7.30 Green: make "No network" pass
- [ ] 7.31 Add design tests of the test and result screens against the agreed pictures, with the parts design § Interface mock leaves out removed from the pictures
- [ ] 7.32 Commit the group

## 8. Local checks

Files: `scripts/`, `ast-grep/`, `metrics/`, `tests/gate_fixtures/`, `.githooks/`, `.claude/settings.json`, `justfile`
Needs: 7

- [ ] 8.1 Wire every check of the Rust and React stacks with the `adopt-check-tools` skill; keep the present secret scan in `.githooks/`; `just check` runs them all
- [ ] 8.2 Show that each check fails on its broken example (`check-gate-fixtures.sh`)
- [ ] 8.3 Fix what the checks find; no baseline, the code is new
- [ ] 8.4 Commit the group

## 9. Documents and release

Files: `README.md`, `AGENTS.md`, `docs/product/requirements.md`, `app/app/Cargo.toml`
Needs: 8

- [ ] 9.1 Write install, run, settings, where the journal is and how to test into `README.md`; bring the commands and layout of `AGENTS.md` to what was built; name the word list's source and licence
- [ ] 9.2 Run `kit version-bump add-trainer-foundation` (0.1.0)
- [ ] 9.3 Commit the group

## Manual checks

none
