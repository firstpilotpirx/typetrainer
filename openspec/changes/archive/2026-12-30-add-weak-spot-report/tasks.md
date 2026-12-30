## 1. Counting rules

Files: `app/app/components/typing/src/core/`
Needs: none

- [x] 1.1 Red: unit tests for "Corrected mistake", "Combination with one wrong letter", "Skipped letter" and "Long pause"
- [x] 1.2 Green: the samples and times of the spots of one test
- [x] 1.3 Red: unit tests for "Unfinished test", "Known weak spots", "New mistakes in a well known letter", "Slow letter", "Learned letter", "Overlapping combinations" and "Mixed up pair"
- [x] 1.4 Green: totals in the history, the choice and order of weak spots, the pairs
- [x] 1.5 Commit the group

## 2. Texts by mistakes

Files: `app/app/components/typing/src/core/`
Needs: 1

- [x] 2.1 Red: unit tests for "Words with the mistakes" and "Numbers with the mistakes", for every kind
- [x] 2.2 Green: practice by mistakes with picked and with named spots
- [x] 2.3 Commit the group

## 3. Journal and API

Files: `app/app/components/typing/`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1, 2

- [x] 3.1 Red: component scenarios "Recorded practice by mistakes", "Trainer started again before practice is typed" and "Report after a restart"
- [x] 3.2 Green: write and read `by`; read one test from the journal
- [x] 3.3 Red: slice scenarios of `weak-spots` and `practice` that `design.md` names
- [x] 3.4 Green: the three new calls, the optional `by` and the answer's `trained`
- [x] 3.5 Generate `api/openapi.yaml` and the schemas again
- [x] 3.6 Commit the group

## 4. Report and My mistakes

Files: `frontend/`
Needs: 3

- [x] 4.1 Red: Vitest for the report: "Report after a test", "Only this test", "Too few samples in the report", "Mixed up pair", "Weak spots cannot be loaded" and "All listed spots"
- [x] 4.2 Green: the report under the results as the agreed mock shows
- [x] 4.3 Red: Vitest for My mistakes: "Trainer started again before practice is typed", "Mistakes of a group", "Too few samples" and "No mistakes in a group"
- [x] 4.4 Green: Random / My mistakes on the Practice page as the agreed mock shows
- [x] 4.5 Red: Playwright for "Report after a test", "One spot of the report" and "All listed spots"
- [x] 4.6 Green: start practice from the report
- [x] 4.7 Add design tests, light and dark, for both screens against the agreed pictures
- [x] 4.8 Commit the group

## 5. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `README.md`, `docs/product/requirements.md`
Needs: 4

- [x] 5.1 Set the version 0.4.0; describe the report and My mistakes in `README.md`; bring weak-spot practice, the report and the counting rules in `docs/product/requirements.md` in line with the specs
- [x] 5.2 Commit the group

Manual checks by the user: none.
