## 1. Choices and letters in the program

Files: `app/app/components/typing/`, `api/`, `frontend/frontend/orval.config.ts`, `frontend/frontend/src/shared/api/`, `frontend/frontend/src/app/`
Needs: none

- [x] 1.1 Red: slice and component scenarios "One choice leaves the others", also when only the keyboard is sent, "Choices of an older version", "Unknown keyboard in the file" and "Keyboard kept after a restart"
- [x] 1.2 Green: the keyboard and the layout among the page's choices, in the file and in both calls
- [x] 1.3 Red: unit tests and slice scenarios "Same share as the weak spot", "Keyboard of this test", "Letter with too few samples" and "Nothing to show yet"
- [x] 1.4 Green: `keyboard_letters` in both reports; generate `api/openapi.yaml` and the schemas again
- [x] 1.5 Generate the schemas for `zod/mini` and use its types in the client; the tests of the page that exist stay green
- [x] 1.6 Commit the group

## 2. Keyboard on the page

Files: `frontend/`
Needs: 1

- [x] 2.1 Red: Vitest for the shared part: "Dactyl with Colemak", "Colemak-DH", "Weakest letter by accuracy", "Switched to speed", "Letter with too few samples", "Nothing to show yet"
- [x] 2.2 Green: the shapes, the layouts, the colour of a key and the picture with its choices
- [x] 2.3 Red: Vitest for both pages: "Keyboard of a period", "Letter picked on the keyboard", "Keyboard of this test", "Practice from the keyboard", "Same keyboard on both pages" a choice that cannot be kept, a choice sent again when a silent trainer answers, and a change that sends only itself
- [x] 2.4 Green: the keyboard on both pages and the shared, kept choices
- [x] 2.5 Red: Playwright for "Keyboard of a period", "Same keyboard on both pages", "Keyboard kept after a restart" and "Practice from the keyboard"; the check of the page's width takes in both pages with every keyboard
- [x] 2.6 Green: what the browser tests still miss
- [x] 2.7 Replace the agreed pictures of Statistics and of the report by those of the mock; add design tests of the other keyboards, light and dark
- [x] 2.8 Lower the limits in `frontend/frontend/.size-limit.json` as the size check names them (R-168); never raise one
- [x] 2.9 Commit the group

## 3. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`
Needs: 2

- [x] 3.1 Set the version 0.7.0 and generate the API description again; describe the keyboard in `README.md` and `docs/product/requirements.md`, where "no on-screen keyboard" is said of typing only
- [x] 3.2 Commit the group

Manual checks by the user: none.
