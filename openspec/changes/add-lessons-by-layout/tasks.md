## 1. Rows, hands and mixes by layout

Files: app/app/components/typing/src/core/, app/app/components/typing/tests/, app/app/components/typing/src/adapters/primary/, api/, frontend/frontend/src/shared/api/
Needs: none

- [ ] 1.1 Red: unit tests of `LayoutEnum` for the lesson order of each row and the letters of each hand in all 4 layouts; slice scenarios "Colemak picked", "Colemak-DH picked", "Dvorak picked", "Hands of Dvorak", "Course of letters" (QWERTY order unchanged), "Course of combinations"
- [ ] 1.2 Green: `Dvorak` and the rows in `LayoutEnum`; groups of letters by layout in the catalogue; the courses by layout; the optional `layout` of `GET /api/lessons` with a 400 for an unknown one; the value `dvorak` in the page settings
- [ ] 1.3 Red: unit and slice tests for "Mix of the home row", "Mix of the home row of Colemak", "Mix passed"; an added line keeps the words of the mix's layout
- [ ] 1.4 Green: the optional `layout` of `LadderStartValueObject`, of `POST /api/lessons` and `POST /api/mistake-practice` in and out, and of `steps` in `POST /api/tests/{id}/keys`; the line writer takes the words of a mix from it
- [ ] 1.5 Run the commands of `api-chain.tsv` in order
- [ ] 1.6 Commit the group

## 2. Journal and progress by layout

Files: app/app/components/typing/src/core/domain/lesson/, app/app/components/typing/src/adapters/secondary/journal/, app/app/components/typing/tests/, app/e2e/
Needs: 1

- [ ] 2.1 Red: slice and component tests for "Recorded layout", "Recorded lesson", "Recorded lines", "Counted after a restart", "No normal test"; a start that trains no letter is written without `layout`
- [ ] 2.2 Green: the optional `layout` in the journal's `steps`
- [ ] 2.3 Red: unit, slice and component tests for "Passed in one layout", "Letter typed before layouts were kept", "Combination in another layout", "Passed after a restart", "Passed in Repeat", "Passed lesson typed again badly", "Passed lessons of a course"
- [ ] 2.4 Green: the progress of letters and of mixes of letters by layout
- [ ] 2.5 Commit the group

## 3. Page

Files: frontend/frontend/src/, frontend/e2e/
Needs: 1, 2

- [ ] 3.1 Red: Vitest for "Dvorak", "Dactyl with Colemak", "Colemak-DH", "Same keyboard on both pages" and for the signs at the row ends of Dvorak on the standard keyboard
- [ ] 3.2 Green: Dvorak in `shared/keyboard`
- [ ] 3.3 Red: Vitest for "Colemak picked", "No layout for other courses", "Same layout on the keyboard", "Several picked before the layout changes", "Course of letters", "Passed lessons of a course"; the session sends the layout with a lesson and Repeat and gives back what the trainer gave
- [ ] 3.4 Green: the choice of the layout in the course of letters as in the accepted mock; the courses asked for by layout; the layout in the typing session
- [ ] 3.5 Red: Playwright: pick Colemak in the course of letters, the home row matches the keyboard picture in Statistics, also after a restart ("Keyboard kept after a restart")
- [ ] 3.6 Green: make it pass
- [ ] 3.7 Commit the group

## 4. Documents and release

Files: README.md, docs/product/requirements.md, app/app/Cargo.toml, app/app/Cargo.lock, api/openapi.yaml
Needs: 1, 2, 3

- [ ] 4.1 README (Courses, Keyboard, older versions) and item 4 of § Words and modes, the keyboard item and item 3 of § Screen (design.md § Replaced decision) of `docs/product/requirements.md`: 4 layouts, letters by layout
- [ ] 4.2 Run `kit version-bump add-lessons-by-layout` (0.14.0)
- [ ] 4.3 Commit the group
