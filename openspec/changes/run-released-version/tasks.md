## 1. Status tells whether someone types

Files: `app/app/components/launcher/src/adapters/primary/serving/http/`, `app/app/components/launcher/src/core/application/clock_service.rs`, `app/app/components/launcher/src/adapters/secondary/clock/`, `api/openapi.yaml`, `frontend/frontend/src/shared/api/schemas.ts`
Needs: none

- [ ] 1.1 Red: unit tests: the status tells `typing` within 30 s after a changing call, not after a reading one and not later
- [ ] 1.2 Green: the clock port with its adapter and integration test, the layer that stamps the calls, the field of the status; generate the API description and the schemas
- [ ] 1.3 Commit the group

## 2. Permanent run in the program

Files: `app/app/components/launcher/`, `app/app/apps/typetrainer/`, `app/app/Cargo.toml`
Needs: 1

- [ ] 2.1 Red: unit tests of the four use cases and slice scenarios for "Turned on", "Turned off", "A trainer started by hand runs", "Another program holds the port at turning on", "Changed settings" and "Another system"
- [ ] 2.2 Green: domain, ports, `TurnOnUseCase`, `TurnOffUseCase`, their commands and texts as in the mock
- [ ] 2.3 Red: slice scenarios for "New version released", "Released while the user types", "New version does not start" and "Released while the permanent run is off"
- [ ] 2.4 Green: `UpdatePermanentRunUseCase` and its command
- [ ] 2.5 Red: slice scenarios for "On", "Off", "After a failed update", "After a later update that worked" and "On but silent"
- [ ] 2.6 Green: `ShowPermanentRunUseCase` and its command
- [ ] 2.7 Red: integration tests of the secondary adapters, the real launchd with a name of its own among them; the job file asks for a start at login ("After a login") and after an end ("After a crash"), and the installed program is a copy of its own ("Work on a branch")
- [ ] 2.8 Green: the adapters, the wiring and `typetrainer service` in the program
- [ ] 2.9 Commit the group

## 3. Built program with the real launchd

Files: `app/e2e/`
Needs: 2

- [ ] 3.1 E2E scenarios for "Turned on", "After a crash", "Turned off", "A trainer started by hand runs", "Changed settings", "New version released", "Released while the permanent run is off", "Work on a branch", "On" and "Off"; every job is unloaded at the end, also after a failure
- [ ] 3.2 Fix what they find in the program; compare the printed texts with the mock
- [ ] 3.3 Commit the group

## 4. Page follows the version

Files: `frontend/frontend/src/app/`, `frontend/frontend/src/features/`, `frontend/e2e/`
Needs: 1

- [ ] 4.1 Red: Vitest for "Nothing under way", "Same place after the reload" (course, capitals, kind in Repeat and the choices in Statistics too), "Test under way", "Results on the screen" (left, and untouched for a minute, a review too) and "Same version again"
- [ ] 4.2 Green: the version and the busy state of `TypingSession`, `use-new-version.ts`, `kept-place.ts` and the start from it
- [ ] 4.3 Playwright in `trainer-server.spec.ts` for "Nothing under way", "Same place after the reload", "Test under way" and "Same version again"
- [ ] 4.4 Commit the group

## 5. Release, version and documents

Files: `scripts/release.sh`, `justfile`, `.claude/kit.yaml`, `CLAUDE.md`, `app/app/Cargo.toml`, `app/app/Cargo.lock`, `app/e2e/Cargo.lock`, `api/openapi.yaml`, `README.md`, `skills/typetrainer/SKILL.md`, `docs/product/requirements.md`
Needs: 2, 3, 4

- [ ] 5.1 `scripts/release.sh`, its recipe `just release`, `release.command` in `.claude/kit.yaml`, § Release of `CLAUDE.md` and its sentence on who starts the trainer
- [ ] 5.2 Set the version 0.12.0 and generate the API description again
- [ ] 5.3 Describe the permanent run in `README.md` (turn on and off, state, files, after changed settings), in the skill (the link is always there; where the program is) and in `docs/product/requirements.md`
- [ ] 5.4 Commit the group

Manual checks by the user: none. After the release the agent turns the permanent run on, on this computer, as the user agreed, and looks at the page.
