## 1. Length in the program

Files: `app/app/components/typing/`
Needs: none

- [x] 1.1 Red: unit tests for "Longer test", "Own length" and "Wrong own length": 10, 90 and 300 seconds are lengths, 9 and 301 are not
- [x] 1.2 Green: replace `TestLengthEnum` with `TestLengthValueObject`, its uses, the API limits and the message of a refused length
- [x] 1.3 Commit the group

## 2. Choice of length on the page

Files: `frontend/`, `api/`
Needs: 1

- [ ] 2.1 Generate `api/openapi.yaml` and the schemas again
- [ ] 2.2 Red: Vitest for "Time left in a long test" and the six ready lengths
- [ ] 2.3 Green: show the time left as `m:ss` from one minute up and offer the six lengths by their names
- [ ] 2.4 Red: Vitest for "Own length" and "Wrong own length" in the field of Custom
- [ ] 2.5 Green: make the field of Custom pass, as the agreed mock shows
- [ ] 2.6 Red: Playwright for "Longer test", "Own length" and "Entering a length is not typing"
- [ ] 2.7 Green: leave the keys of a text field out of the session
- [ ] 2.8 Add a design test, light and dark, for the waiting screen with the field of Custom open, against the agreed pictures
- [ ] 2.9 Commit the group

## 3. Version and documents

Files: `app/app/Cargo.toml`, `app/app/Cargo.lock`, `README.md`, `docs/product/requirements.md`
Needs: 2

- [ ] 3.1 Set the version 0.2.0; name the new lengths in `README.md` and `docs/product/requirements.md`
- [ ] 3.2 Commit the group
