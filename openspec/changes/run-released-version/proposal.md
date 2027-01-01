## Why

The user wants the released version of the trainer to be always open at one address. Today `typetrainer serve` runs
only while someone keeps it started: an agent or the user starts it on request, and it ends with its command. After a
release the running trainer stays on the old version until someone stops it, builds the new one and starts it again. So
the page is often not there, or it is an old one.

## What Changes

- The released version from `main` runs all the time on one fixed port, so one saved link always opens the trainer.
- It starts by itself after a login or a restart of the computer, and again after a crash.
- When a new version is released, the running trainer is replaced by it without any action of the user, on the same port.
- Work on a branch never touches it: a build or a test of unreleased code neither replaces the running program nor takes
  its port.
- A new version that does not build or start leaves the previous one running, and the reason is written where the user
  or an agent can find it.
- One command turns the permanent run on, one turns it off, and one shows its state: the version, the link, and the last
  failed update.

Current stage: idea. Target stage: MVP.
Scope: the permanent run of the released version on the user's own computer, and its replacement after a release.
Acceptance bar: after a release, the same link shows the new version with no manual step; after a restart of the computer
the link opens the trainer; a failed update leaves the old version at the link.
Out of scope: access from other devices, a remote host or remote build, installation on other people's computers, a
change of the typing tests or the statistics.
Interface: CLI/TUI.

## Capabilities

### Modified Capabilities

- `trainer-server`: a permanent run that starts by itself and moves to each newly released version on the same port.

## Impact

- The commands of the program or of the repository that turn the permanent run on and off and show its state.
- The release steps in `CLAUDE.md` § Release, when the release itself triggers the replacement.
- `skills/typetrainer/SKILL.md` and `README.md`: how to open the trainer that always runs.

## Open points

- What "new version released" means: proposed, a new `vX.Y.Z` tag on `main`, not every commit on `main`.
- What triggers the replacement: proposed, the release command on this computer, as its last step; the other choice is a
  regular check for a new tag.
- Which port: proposed, the port the settings already name, so the present link stays valid.
- Which systems: proposed, macOS first, with the system's own service manager.
- A test in progress at the moment of the replacement: proposed, wait until no test is running, so no typing is lost.
- An open page after the replacement: proposed, it loads the new version at the next visit or reload.
- The target version: proposed 0.10.0; when `add-lessons` is released first, the next minor version after it.

## Release

SemVer: MINOR — a new way to run the trainer, and the existing commands keep working.
Target version: 0.10.0.
