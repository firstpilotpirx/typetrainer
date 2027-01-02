## 1. Lessons in the core

Files: `app/app/components/typing/src/core/`
Needs: none

- [x] 1.1 Red: unit tests of practice by steps as a lesson: a mix begins at `mixed`, "Mix of the home row", "Long words" (6 new words of that length), "Capitals on", "No capitals in keys", the words of the whole list when the part has none for an item, and when all have passed ("Last step passed")
- [x] 1.2 Green: the mark of a lesson in the start, its first step, its words and capitals, its end and its length
- [x] 1.3 Red: unit tests of the courses: "Course of letters", "Course of combinations", "Letter in no word", "No long words", a part with one lesson only has no mix
- [x] 1.4 Green: the courses from the catalogue
- [x] 1.5 Red: unit tests of the progress: "Passed lessons of a course", "One of two passed", "Mix passed", "Passed in Repeat", "Passed lesson typed again badly", "Begun lesson", "Passed lesson goes wrong again", "Continue", "All passed"
- [x] 1.6 Green: the progress in the history, the state, the count and the next lesson
- [x] 1.7 Commit the group

## 2. Calls and journal

Files: `app/app/components/typing/`, `app/app/apps/`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1

- [x] 2.1 Red: slice and component scenarios of "Recorded lesson" and "Passed after a restart", also on a real folder; the journal refuses 3600 seconds without the mark of a lesson
- [x] 2.2 Green: the mark of a lesson in the journal
- [x] 2.3 Red: slice scenarios of `lessons` and `practice` that the design gives this level; integration tests of the two new calls and of `done`, with every refusal
- [x] 2.4 Green: the use cases and the calls; generate `api/openapi.yaml` and the schemas again
- [x] 2.5 Commit the group

## 3. Page

Files: `frontend/`
Needs: 2

- [ ] 3.1 Red: Vitest for the typing session: a lesson starts, grows, ends by `done` at the time of its last key, "Time of a lesson", "Again", a lesson sent again after the trainer was restarted
- [ ] 3.2 Green: the wish for a lesson in the session
- [ ] 3.3 Red: Vitest for the screens: "Places", "Place of a lesson", "Course of letters", "Passed lessons of a course", "Two letters together", "Begun lesson", "Passed lesson goes wrong again", "Continue", "Any lesson is open", "No switch for numbers", "No length", "Stopped lesson", "Next lesson from the results", "Back to the courses", "One spot of the report", "Practice from the keyboard", "Back to the choice", "Two modes", "No samples yet"
- [ ] 3.4 Green: Courses, Repeat, the menu, the typing screen and the results of a lesson; delete what only full practice used
- [ ] 3.5 Red: Playwright for "Places", "Last step passed", "Back to the courses", "Two modes" and "Practice from the keyboard" on the built program; the check of the page's width takes in Courses and Repeat
- [ ] 3.6 Green: what the browser tests still miss
- [ ] 3.7 Replace the pictures of the Practice page by design tests of the six screens of the mock, light and dark
- [ ] 3.8 Commit the group

## 4. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`, `skills/typetrainer/SKILL.md`, `openspec/changes/add-lessons/design.md`
Needs: 3

- [ ] 4.1 Set the version 0.11.0 and generate the API description again; describe Courses, lessons and Repeat in `README.md`; in `docs/product/requirements.md` replace the items the proposal names under Replaced decisions; and in the skill where it names practice
- [ ] 4.2 Run the released 0.10.0 on a made-up journal with a lesson and write into the design what it does with these lines
- [ ] 4.3 Commit the group

Manual checks by the user: none.
