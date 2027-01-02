## 1. Counting of the review

Files: `app/app/components/typing/src/core/domain/review/`, `app/app/components/typing/src/core/domain/mod.rs`
Needs: none

- [x] 1.1 Red: unit tests for the scenarios of `key-review` that `design.md` names as unit
- [x] 1.2 Green: the marked text, the mistakes with their erased letters, the numbers of correction of a test and their sum
- [x] 1.3 Commit the group

## 2. Counting of the weak spots over time

Files: `app/app/components/typing/src/core/domain/weakprogress/`, `app/app/components/typing/src/core/domain/weakspot/`, `app/app/components/typing/src/core/domain/statistics/`
Needs: 1

- [x] 2.1 Red: unit tests for the scenarios of `weak-progress` that `design.md` names as unit
- [x] 2.2 Green: the state of every spot at the end of each day and, for the day, after each test, the counts, the rows, the points, and the line of one spot over tests and practice
- [x] 2.3 Commit the group

## 3. Calls

Files: `app/app/components/typing/src/core/application/`, `app/app/components/typing/src/adapters/`, `app/app/components/typing/src/lib.rs`, `app/app/components/typing/tests/`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1, 2

- [x] 3.1 Red: slice and component scenarios of `key-review` and `weak-progress` that `design.md` names
- [x] 3.2 Green: the use cases and the four calls
- [x] 3.3 Generate `api/openapi.yaml` and the schemas again
- [x] 3.4 Measure the weak spots and the history of all time on an invented journal of 2000 tests in a release build, the journal kept outside the repository; write the numbers into `design.md`; over 2 seconds make the reading faster, not the promise weaker
- [x] 3.5 Commit the group

## 4. Command and skill

Files: `app/app/apps/typetrainer/`, `app/app/components/typing/src/adapters/primary/statistics/cli/`, `app/e2e/`, `skills/typetrainer/SKILL.md`
Needs: 3

- [x] 4.1 Red: E2E scenarios "Progress of the weak spots" and "Corrections of a period"; unit tests for the options that do not go together
- [x] 4.2 Green: `stats --view`
- [x] 4.3 Tell in the agent skill when to ask for each view and how to read its numbers; "Tests and practice are never mixed" gets its exception
- [x] 4.4 Commit the group

## 5. Page

Files: `frontend/`, `openspec/changes/add-key-review-and-weak-progress/mock/`
Needs: 3

- [x] 5.1 Red: Vitest for the scenarios that `design.md` names
- [x] 5.2 Green: the three views, the review and its button in the results, as the agreed mock shows
- [x] 5.3 Red: Playwright for "Old test", "From the results" and "Learned letter"
- [x] 5.4 Green: what the browser tests still miss
- [x] 5.5 Add design tests, light and dark, against the agreed pictures; draw the typing view and the results with their one new part from their older mocks
- [x] 5.6 Commit the group

## 6. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`
Needs: 4, 5

- [x] 6.1 Set the version 0.10.0 and generate the API description again; describe the review, the history and the progress of the weak spots in `README.md` and in "Reports and statistics" and "Counting rules" of `docs/product/requirements.md`; the lines there and in `README.md` that keep tests and practice apart get the exception of the weak spots
- [x] 6.2 Commit the group

Manual checks by the user: none.
