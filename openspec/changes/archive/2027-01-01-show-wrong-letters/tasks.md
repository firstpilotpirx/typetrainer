## 1. Typed letter in the model

Files: `frontend/frontend/src/features/typing-test/model/`
Needs: none

- [x] 1.1 Red: Vitest in `typing-state.test.ts` for "Wrong letter below the expected one", "Several wrong letters in a row", "Removed mistake", "Another wrong letter at the same place", "Wrong space" and "Wrong Enter"; nothing is given for right, corrected, current and coming places
- [x] 1.2 Green: the function that gives the letter to show at a place, and the shown test that hands it on
- [x] 1.3 Commit the group

## 2. Typed letter on the screen

Files: `frontend/frontend/src/features/typing-test/components/`, `frontend/frontend/src/app/`, `frontend/e2e/`
Needs: 1

- [x] 2.1 Red: Vitest in `typing-screen.test.tsx`: the wrong letter's element names the typed letter, the others name none, and the text content stays the text to type; Playwright in `typing-test.spec.ts` for "Wrong letter below the expected one" (the text does not move) and "Removed mistake", in `practice.spec.ts` for "Wrong letter in practice"
- [x] 2.2 Red: design tests, light and dark: replace `typing-screen/typing-*.design.png` by `mock/accepted-*.png` and compare its parts, with a typed space in "never"; replace `typing-screen/steps-*.design.png` by `mock/steps-*.png`
- [x] 2.3 Green: the letter below the expected one, its size tokens and the generated `theme.css`
- [x] 2.4 Commit the group

## 3. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`, `README.md`, `docs/product/requirements.md`
Needs: 2

- [x] 3.1 Set the version 0.9.0 and generate the API description again; describe the wrong letters in `README.md` and `docs/product/requirements.md`
- [x] 3.2 Commit the group

Manual checks by the user: none.
