## Why

The user wants the released version of the trainer to be always open at one address. Today `typetrainer serve` runs
only while someone keeps it started: an agent or the user starts it on request, and it ends with its command. After a
release the running trainer stays on the old version until someone stops it, builds the new one and starts it again. So
the page is often not there, or it is an old one. The user keeps the page open in the browser all the time, in their
words: "i always have current page in browser so it must auto reload when new version released".

## What Changes

- The released version runs all the time at the port the settings name, so one saved link always opens the trainer.
- It starts by itself after a login or a restart of the computer, and again after a crash. macOS only for now, with the
  service manager of the system.
- The release command of this repository replaces the running trainer as its last step, on the same port. A release is a
  new `vX.Y.Z` tag, not every commit on `main`; a version that does not build is never released.
- The replacement waits for the end of a test under way, at most 10 minutes. No typed key is lost either way.
- An open page loads the new version by itself. It waits for the end of a test under way, and for results being read; it
  stays at the same place with the same lesson or practice, length and other choices.
- Work on a branch never touches it: the running program is a copy outside every checkout, and only a release or the
  command that turns it on replaces that copy.
- A new version that does not start is taken back: the previous one runs again, and the reason is kept for the state
  command.
- Three commands for the user turn the permanent run on, turn it off and show its state: the version, the link and the
  last failed update. A fourth one, for the release, updates it.

Current stage: idea. Target stage: MVP.
Scope: the permanent run of the released version on the user's own computer, its replacement after a release, and the
reload of the open page.
Acceptance bar: after a release, the same link and the already open page show the new version with no manual step; after a
restart of the computer the link opens the trainer; a failed update leaves the old version at the link.
Out of scope: access from other devices, a remote host or remote build, installation on other people's computers, a
permanent run on Linux or Windows, a check for new versions over the network, a change of the typing tests or the
statistics.
Interface: CLI/TUI (the commands of the permanent run); the page shows nothing new, it only reloads;
mock agreed: [mock](mock/index.tsx), pictures [dark](mock/accepted-dark.png), [light](mock/accepted-light.png).

## Capabilities

### Modified Capabilities

- `trainer-server`: a permanent run that starts by itself and moves to each newly released version on the same port, and
  an open page that follows it.

## Impact

- The program: new commands in the `launcher` component; the status call also tells whether someone is typing.
- The page: it compares the version of the trainer with the one it was loaded from.
- The release: a release script of the repository, named in `.claude/kit.yaml` and `CLAUDE.md` § Release.
- `skills/typetrainer/SKILL.md`, `README.md` and `docs/product/requirements.md`.

## Open points

None.

## Release

SemVer: MINOR — a new way to run the trainer, and the existing commands keep working.
Target version: 0.12.0.
