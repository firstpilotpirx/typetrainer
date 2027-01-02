## 1. Kept choices and keyboards in the program

Files: app/app/components/typing/, api/, frontend/frontend/src/shared/api/
Needs: none

- [x] 1.1 Red: unit tests for the new keyboards' names and for the two choices in the value objects, the record and the messages; slice and component scenarios "Two separate choices", component scenarios "Choices from before this one" and "New keyboard kept"
- [x] 1.2 Green: the 10 values of `KeyboardEnum`; the two choices, off at first, through the page settings, the record and both messages
- [x] 1.3 Run the commands of `api-chain.tsv` in order
- [x] 1.4 Commit the group

## 2. One picture for every keyboard

Files: frontend/frontend/src/shared/keyboard/, frontend/frontend/src/shared/ui/select/
Needs: 1

- [x] 2.1 Red: Vitest for "Totem", "Number of keys", "Layout on a new keyboard", "Groups of the list", "Every sign on the standard keyboard", "Shift without outer columns"; the select shows groups
- [x] 2.2 Green: the shapes as data from `mock/shapes.ts` and one component in place of `DactylBoard` and `StandardBoard`; the three Dactyls get their new shape; "Dactyl with Colemak", "Colemak-DH" and "Dvorak" stay green in every keyboard
- [x] 2.3 Red: Vitest for the sign-to-key rule (capital letter, sign with Shift, space, Enter, no key) and for the looks next, held right and held wrong, the Shift of the other hand
- [x] 2.4 Green: the rule and the marks of the picture, for a picture without numbers
- [x] 2.5 Commit the group

## 3. The keyboard on the typing screen

Files: frontend/frontend/src/features/typing-test/, frontend/frontend/src/app/
Needs: 1, 2

- [x] 3.1 Red: Vitest of the session for "Right key held", "Key released", "Wrong key", "Another layout on the computer", "Two keys at once", "Page left with a key held"; the journal gets the same events as before
- [x] 3.2 Green: the held keys in the typing session
- [x] 3.3 Red: Vitest for "Keyboard turned on in a lesson", "Keyboard off at first", "Turned on while typing", "One choice for lessons and Repeat", "Tests have their own choice", "Chosen in a lesson", "Layout picked in a mix of letters", "Layout picked in a test", "Typing right after a choice", "No choice while typing", "Next letter", "Capital letter", "Symbol with Shift", "Space is next", "Sign without a key"
- [x] 3.4 Green: the switch, the choices and the picture below the text as in the accepted mock; the two kept choices in the session; the lesson asked for anew when its layout changes
- [x] 3.5 Commit the group

## 4. Browser tests and pictures

Files: frontend/e2e/
Needs: 1, 2, 3

- [x] 4.1 Red: Playwright for "Keyboard turned on in a lesson", "Turned on while typing", "Keyboard still on after a restart", "Chosen in a lesson", "Layout picked in a mix of letters", "Typing right after a choice", "Next letter", "Right key held", "Key released"; no page wider than the window with the ErgoDox
- [x] 4.2 Green: make them pass
- [x] 4.3 Design tests, light and dark: the typing screen before and while typing against `mock/accepted-*.png` and `mock/typing-*.png`, every keyboard against `mock/boards-*.png`
- [x] 4.4 Take the older pictures with a keyboard or the row under the hint anew (design.md § Interface mock) after comparing them with the old ones
- [x] 4.5 Commit the group

## 5. Documents and release

Files: README.md, docs/product/requirements.md, app/app/Cargo.toml, app/app/Cargo.lock, api/openapi.yaml
Needs: 1, 2, 3, 4

- [x] 5.1 README (§ Keyboard, tests and lessons) and `docs/product/requirements.md`: item 1 of § Screen, item 6 of § Reports and statistics, § Out of scope for version 1
- [x] 5.2 Run `kit version-bump show-keyboard-in-lessons` (0.15.0)
- [x] 5.3 Commit the group

Manual checks by the user: none.
