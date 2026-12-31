## 1. Steps in the core

Files: `app/app/components/typing/src/core/`
Needs: none

- [x] 1.1 Red: unit tests of the pick: "All kinds", "One kind", "Overlapping combinations", too few samples and no mistakes
- [x] 1.2 Green: the pick of the mistakes from the history
- [x] 1.3 Red: unit tests of the words of a line: "Width of a line", "Steps of a letter", "Steps of a combination", "Steps of a word", "Steps of a digit", "Steps of a symbol", also with a word list that has nothing for a step
- [x] 1.4 Green: the words of a line for a mistake and a step
- [x] 1.5 Red: unit tests of the step and the turn: "Line typed well", "Line typed badly", "Line typed fairly", "Corrected letter", "Skipped letter", "Turns", "Passed mistake", "All passed before the end", a late line of a step already left, and exactly 96 % and 90 %
- [x] 1.6 Green: the step after a line and the turn
- [x] 1.7 Red: unit tests of the summary: "Passed and stopped" and "Mistake without a finished line"
- [x] 1.8 Green: the summary for the results
- [x] 1.9 Commit the group

## 2. Calls and journal

Files: `app/app/components/typing/`, `app/app/apps/`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1

- [x] 2.1 Red: slice and component scenarios of "Recorded lines", "Counted after a restart", "No normal test", "Trainer stops during practice", also on a real folder
- [x] 2.2 Green: the start by steps and the added lines in the history and the journal; the text of a test grows
- [x] 2.3 Red: slice scenarios of `mistake-practice` and `practice` that the design gives this level
- [x] 2.4 Green: the calls for the choice, the start, the next line and the trained mistakes in the results; generate `api/openapi.yaml` and the schemas again
- [x] 2.5 Commit the group

## 3. Page

Files: `frontend/`
Needs: 2

- [x] 3.1 Red: Vitest for the typing session: "Lines ahead", "Trainer stops during practice", a line that ends with Enter, "Length of practice", "Practise again"
- [x] 3.2 Green: a text that grows, its calls and its own length
- [x] 3.3 Red: Vitest for the screens: "Two modes", "All kinds", "One kind", "No samples yet", "No mistakes now", "The next text follows new mistakes", "One spot of the report", "All listed spots", "Step on the screen", "Last line", "Passed and stopped", results without weak spots and keyboard
- [x] 3.4 Green: the choice, the steps on the typing screen, the results
- [x] 3.5 Red: Playwright for "Line typed well", "Step on the screen", "Last line" and "Two modes" on the built program; the check of the page's width takes in the new screens
- [x] 3.6 Green: what the browser tests still miss
- [x] 3.7 Replace the agreed pictures of the Practice page as the user agreed; add design tests of the typing screen and the results of the mock, light and dark
- [x] 3.8 Commit the group

## 4. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`, `skills/typetrainer/SKILL.md`
Needs: 3

- [x] 4.1 Set the version 0.8.0 and generate the API description again; describe the two modes and the steps in `README.md` and `docs/product/requirements.md`, and in the skill where it names practice
- [x] 4.2 Run the released 0.7.0 on a made-up journal with practice by steps and write into the design what it does with these lines
- [x] 4.3 Commit the group

Manual checks by the user: none.
