## 1. Length in the program

Files: `app/app/components/typing/`
Needs: none

- [x] 1.1 Red: unit tests for "Longer test", "Own length" and "Wrong own length": 10, 90 and 300 seconds are lengths, 9 and 301 are not
- [x] 1.2 Green: replace `TestLengthEnum` with `TestLengthValueObject`, its uses, the API limits and the message of a refused length
- [x] 1.3 Commit the group

## 2. Choice of length on the page

Files: `frontend/`, `api/`
Needs: 1

- [x] 2.1 Generate `api/openapi.yaml` and the schemas again
- [x] 2.2 Red: Vitest for "Time left in a long test" and the six ready lengths
- [x] 2.3 Green: show the time left as `m:ss` from one minute up and offer the six lengths by their names
- [x] 2.4 Red: Vitest for "Own length" and "Wrong own length" in the field of Custom
- [x] 2.5 Green: make the field of Custom pass, as the agreed mock shows
- [x] 2.6 Red: Playwright for "Longer test", "Own length" and "Entering a length is not typing"
- [x] 2.7 Green: leave the keys of a text field out of the session
- [x] 2.8 Add a design test, light and dark, for the waiting screen with the field of Custom open, against the agreed pictures
- [x] 2.9 Keep the last time under the chart of the results whole for a test of 100 seconds or more, Playwright first
- [x] 2.10 Commit the group

## 3. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `README.md`, `docs/product/requirements.md`
Needs: 2

- [ ] 3.1 Set the version 0.2.0; name the new lengths in `README.md` and `docs/product/requirements.md`
- [ ] 3.2 Commit the group
