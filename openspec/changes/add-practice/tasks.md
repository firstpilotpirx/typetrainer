## 1. Texts of practice

Files: `app/app/components/typing/src/core/`
Needs: none

- [x] 1.1 Red: unit tests for "Groups of combinations", "Chosen letters", "Combinations of a group", "Left hand", "Bottom row", "Long words", "Numbers of the left hand", "Brackets" and "Capitals on"
- [x] 1.2 Green: the groups, the choice of practice and its text in the core
- [x] 1.3 Red: unit test for "Practice leaves tests alone"
- [x] 1.4 Green: only normal tests feed the recent words
- [x] 1.5 Commit the group

## 2. Journal and API

Files: `app/app/components/typing/`, `api/`
Needs: 1

- [x] 2.1 Red: component scenarios "Recorded practice" and "Journal of an older version"
- [x] 2.2 Green: write and read the practice of a test
- [x] 2.3 Red: slice scenarios of `practice`, "Group without words" and "No capitals for numbers and symbols" included
- [x] 2.4 Green: `GET /api/practice` and optional `practice` in `POST /api/timed-tests` and in `start`
- [x] 2.5 Generate `api/openapi.yaml` and the schemas again
- [x] 2.6 Commit the group

## 3. Practice page

Files: `frontend/`
Needs: 2

- [ ] 3.1 Red: Vitest for the choice of what, group and single items, for "Group without words", the switch of capital letters, "Small letter for a capital one", "Symbol typed with Option", "Wrong symbol typed with Option" and "Dead key"
- [ ] 3.2 Green: the choice of practice as the agreed mock shows, and Practice in the menu
- [ ] 3.3 Red: Playwright for "New practice text", "Back to the choice" and "Brackets"
- [ ] 3.4 Green: run practice on the typing screen with its name; take symbols typed with Option
- [ ] 3.5 Add design tests, light and dark, for the choice of practice against the agreed pictures
- [ ] 3.6 Commit the group

## 4. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `README.md`, `docs/product/requirements.md`
Needs: 3

- [ ] 4.1 Set the version 0.3.0; describe practice in `README.md`; bring the lines on chosen practice and on what is out of scope in `docs/product/requirements.md` in line with the spec
- [ ] 4.2 Commit the group
