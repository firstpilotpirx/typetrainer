## 1. Counting

Files: `app/app/components/typing/`
Needs: none

- [ ] 1.1 Tests that hold what the program already does: unit test and component scenario "Enter is no weak spot", slice scenario "Results with Enter", component scenario "Recorded Enter"
- [ ] 1.2 Fix the core where one of them fails
- [ ] 1.3 Commit the group

## 2. Typing screen

Files: `frontend/`
Needs: none

- [ ] 2.1 Red: Vitest for "Enter moves to the next line", "Space instead of Enter", "Enter inside a line", "Switch is off", "Switching before typing", "Hidden while typing", "Kept after a restart" and "Enter" as a name in a mixed up pair
- [ ] 2.2 Green: the text with Enter, the switch, its keeping
- [ ] 2.3 Red: Playwright for "Enter moves to the next line", "Recorded Enter" and "Kept after a restart"
- [ ] 2.4 Green: what the browser tests still miss
- [ ] 2.5 Add design tests, light and dark, against the agreed pictures
- [ ] 2.6 Commit the group

## 3. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`, `openspec/changes/add-progress-and-agent-access/proposal.md`
Needs: 1, 2

- [ ] 3.1 Set the version 0.5.0 and generate the API description again; describe the switch in `README.md` and `docs/product/requirements.md`, where the Storage row gets "choices made on the page in the browser"; move the target version of `add-progress-and-agent-access` to 0.6.0
- [ ] 3.2 Commit the group

Manual checks by the user: none.
