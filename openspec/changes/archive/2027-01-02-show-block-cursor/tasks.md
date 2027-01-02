## 1. Solid block at the place to type

Files: `frontend/frontend/src/features/typing-test/components/`, `frontend/e2e/`
Needs: none

- [x] 1.1 Red: Playwright in `typing-test.spec.ts` for "Next letter on the block", "Next place is a space" and "Block after a wrong letter"; design tests, light and dark: replace `typing-screen/{typing,steps,enter-before,enter-typing}-*.design.png` by the pictures in `mock/`, which covers "Next place is Enter"
- [x] 1.2 Green: the look of the current letter in `text-to-type.tsx`
- [x] 1.3 Commit the group

## 2. Version

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`
Needs: 1

- [x] 2.1 Set the version 0.9.1 and generate the API description again
- [x] 2.2 Commit the group

Manual checks by the user: none.
