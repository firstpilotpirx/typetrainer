## 1. Counting

Files: `app/app/components/typing/src/core/`
Needs: none

- [x] 1.1 Red: unit tests for "Last 7 days", "Test before midnight", "Day without a test" and "All time of a new user"
- [x] 1.2 Green: periods, the period before and their slots
- [x] 1.3 Red: unit tests for "Long and short test", "Better than before" and "Known accuracy and speed", and for the consistency of a spot
- [x] 1.4 Green: the statistics of a period and of one spot from the facts of the journal
- [x] 1.5 Commit the group

## 2. Calls

Files: `app/app/components/typing/`, `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1

- [x] 2.1 Red: integration tests on a real folder: a missing journal is an empty history and makes no folder or file, a journal that is there keeps its content and rights; slice scenarios of `progress-statistics` that `design.md` names
- [x] 2.2 Green: the port for today, the reading without a trace and the two calls
- [x] 2.3 Generate `api/openapi.yaml` and the schemas again
- [x] 2.4 Measure a question for all time on an invented journal of 2000 tests in a release build; over 2 seconds skip the lines of key releases before parsing; write the number into `design.md`
- [x] 2.5 Commit the group

## 3. Command and skill

Files: `app/app/apps/typetrainer/`, `app/app/components/`, `app/e2e/`, `skills/typetrainer/SKILL.md`
Needs: 2

- [x] 3.1 Red: E2E scenarios "Statistics without the server", "Same numbers as the page", "No journal yet", "Wrong wish" and "Something cannot be read"
- [x] 3.2 Green: the command `stats`
- [x] 3.3 Write the agent skill
- [x] 3.4 Commit the group

## 4. Statistics page

Files: `frontend/`
Needs: 2

- [x] 4.1 Red: Vitest for the scenarios of `progress-statistics` that `design.md` names
- [x] 4.2 Green: the page as the agreed mock shows
- [x] 4.3 Red: Playwright for "Opened without a test before", "A new test counts at once" and "One combination"
- [x] 4.4 Green: what the browser tests still miss
- [x] 4.5 Add design tests, light and dark, against the agreed pictures
- [x] 4.6 Commit the group

## 5. Trial with an agent

Files: `skills/typetrainer/SKILL.md`, `openspec/changes/add-progress-and-agent-access/design.md`
Needs: 3, 4

- [x] 5.1 On an invented journal, let a fresh agent with the skill do "Open the trainer" and "Question about progress"; write what happened into `design.md` and fix the skill where it failed
- [x] 5.2 Commit the group

## 6. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`, `AGENTS.md`
Needs: 5

- [x] 6.1 Set the version 0.6.0 and generate the API description again; describe the page, the command and the skill in `README.md`; bring "Over time" in `docs/product/requirements.md` in line with the specs; the skill in `AGENTS.md` is no longer planned
- [x] 6.2 Commit the group

Manual checks by the user: none.
