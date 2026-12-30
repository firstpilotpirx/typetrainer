## 1. Counting

Files: `app/app/components/typing/`
Needs: none

- [x] 1.1 Tests that hold what the program already does: unit test and component scenario "Enter is no weak spot", slice scenario "Results with Enter", component scenario "Recorded Enter"
- [x] 1.2 Fix the core where one of them fails
- [x] 1.3 Commit the group

## 2. Keeping the choice

Files: `app/app/components/typing/`, `api/`, `frontend/frontend/src/shared/api/`
Needs: 1

- [x] 2.1 Red: slice and component scenarios "First start", "Changed on the page", "File of page choices is damaged", "Choice cannot be kept" and "Kept after a restart"
- [x] 2.2 Green: the two calls and the file; generate `api/openapi.yaml` and the schemas again
- [x] 2.3 Commit the group

## 3. Typing screen

Files: `frontend/`
Needs: 2

- [x] 3.1 Red: Vitest for "Enter moves to the next line", "Space instead of Enter", "Enter inside a line", "Switch is off", "Switching before typing", "Hidden while typing", "Kept after a restart", "Choice cannot be kept" and "Enter" as a name in a mixed up pair
- [x] 3.2 Green: the text with Enter, the switch, its loading and sending
- [x] 3.3 Red: Playwright for "Enter moves to the next line", "Recorded Enter" and "Kept after a restart"
- [x] 3.4 Green: what the browser tests still miss
- [x] 3.5 Add design tests, light and dark, against the agreed pictures
- [x] 3.6 Commit the group

## 4. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`, `openspec/changes/add-progress-and-agent-access/proposal.md`
Needs: 3

- [ ] 4.1 Set the version 0.5.0 and generate the API description again; describe the switch in `README.md` and `docs/product/requirements.md`; move the target version of `add-progress-and-agent-access` to 0.6.0
- [ ] 4.2 Commit the group

Manual checks by the user: none.
