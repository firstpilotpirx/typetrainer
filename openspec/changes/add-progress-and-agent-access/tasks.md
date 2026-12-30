## 1. Counting

Files: `app/app/components/typing/src/core/`
Needs: none

- [ ] 1.1 Red: unit tests for "Last 7 days", "Test before midnight", "Day without a test" and "All time of a new user"
- [ ] 1.2 Green: periods, the period before and their slots
- [ ] 1.3 Red: unit tests for "Long and short test", "Better than before" and "Known accuracy and speed", and for the consistency of a spot
- [ ] 1.4 Green: the statistics of a period and of one spot from the facts of the journal
- [ ] 1.5 Measure a question for all time on an invented journal of 2000 tests in a release build; over 2 seconds skip the keys of tests outside the period early; write the number into `design.md`
- [ ] 1.6 Commit the group

## 2. Calls

Files: `app/app/components/typing/`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1

- [ ] 2.1 Red: slice scenarios of `progress-statistics` that `design.md` names
- [ ] 2.2 Green: the port for today, the reading without a trace and the two calls
- [ ] 2.3 Generate `api/openapi.yaml` and the schemas again
- [ ] 2.4 Commit the group

## 3. Command and skill

Files: `app/app/apps/typetrainer/`, `app/app/components/`, `app/e2e/`, `skills/typetrainer/SKILL.md`
Needs: 2

- [ ] 3.1 Red: E2E scenarios "Statistics without the server", "Same numbers as the page", "No journal yet" and "Wrong wish"
- [ ] 3.2 Green: the command `stats`
- [ ] 3.3 Write the agent skill
- [ ] 3.4 Commit the group

## 4. Statistics page

Files: `frontend/`
Needs: 2

- [ ] 4.1 Red: Vitest for the scenarios of `progress-statistics` that `design.md` names
- [ ] 4.2 Green: the page as the agreed mock shows
- [ ] 4.3 Red: Playwright for "Opened without a test before", "A new test counts at once" and "One combination"
- [ ] 4.4 Green: what the browser tests still miss
- [ ] 4.5 Add design tests, light and dark, against the agreed pictures
- [ ] 4.6 Commit the group

## 5. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`, `CLAUDE.md`
Needs: 3, 4

- [ ] 5.1 Set the version 0.6.0 and generate the API description again; describe the page, the command and the skill in `README.md`; bring "Over time" in `docs/product/requirements.md` in line with the specs; the skill in `CLAUDE.md` is no longer planned
- [ ] 5.2 Commit the group

Manual checks by the user: none.
