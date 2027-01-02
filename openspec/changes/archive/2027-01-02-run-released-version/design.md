# Design

## Context

`typetrainer serve` runs in a terminal and knows nothing of the system. The page already survives a restart of the trainer: it keeps the keys that are not confirmed and sends them again, and the trainer reads a test under way from the journal. It asks `GET /api/status` every 2 seconds, which already tells the version. A release is made by `kit release`, in a worktree detached at the released commit of `main`.

Tried on macOS 27 with a throwaway job: a job killed 9 s after its start is back within the 10 s launchd puts between two starts; `launchctl kickstart -k` waits out those 10 s, while unloading and loading the job starts it at once; an unloaded job leaves nothing behind.

## Goals / Non-Goals

**Goals:** one link that always shows the released version; no lost key; a failed update changes nothing for the user.

**Non-Goals:** other systems than macOS; a check for new versions over the network; several versions side by side.

## Interface mock

[mock](mock/index.tsx), accepted: [dark](mock/accepted-dark.png), [light](mock/accepted-light.png) — what the commands of the permanent run print.

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Look of the commands | the marks and texts of `typetrainer serve` | — | accepted in the first round |

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Who keeps it running | a launchd agent of the user with `RunAtLoad` and `KeepAlive` | part of macOS; starts after a login and after a crash; no rights of an administrator | a process that watches another one: who starts it? |
| What runs | a copy of the program in `~/.local/share/typetrainer/service/`, started as `serve` | no build, branch or deleted worktree can touch it; the page and the port stay those of `serve` | the program in a checkout's `target/` |
| Commands | `typetrainer service on`, `off`, `status`, `update` | the program installs itself, so the release needs no installer | shell scripts |
| What triggers the replacement | the last step of the release, `service update` run by the program just built | a release is made on this computer; no wait and no network | a regular check for a new tag |
| A version that does not build | is never tagged: the release builds before it tags, so the running version stays and the release itself tells why | nothing to take back | a note of a failed build in the state |
| How it restarts | unload the job, wait until it is gone, load it | at once, and a changed job file is taken over too | `kickstart -k`: up to 10 s without the page |
| When a start counts as good | the trainer answers with the expected version within 15 s | the same call the page uses | the job is loaded: says nothing about the page |
| Failed start | the kept copy of the previous program goes back and is started; version, time and the last lines of the log are kept in `failed-update.json`; exit code 1 | the user has a page in any case | keep the new one and hope |
| A test under way | `GET /api/status` tells `typing`: a changing call came in the last 30 s. The update asks each second and waits at most 10 minutes | a page sends its keys every second; a pause of 30 s is no typing; a lesson may last an hour, and the page brings its keys to the new version anyway | the page tells the trainer when a test begins and ends: a closed page never tells the end |
| `service on` while it is on | installs this program and starts it anew, without a wait | takes over changed settings; one rule | refuse |
| `service on` beside a trainer started by hand | refuse and name what to do | two trainers would fight for the port | stop a process the command did not start |
| Another name of the job | the variable `TYPETRAINER_SERVICE_NAME`, for tests only; the job file also carries the `HOME` of the command | the end-to-end tests use the real launchd beside the user's own job | a fake `launchctl` in the end-to-end tests |
| When the page loads itself again | the version that `GET /api/version` tells differs from the first one it got | works for any restart with another version, also by hand | a push channel |
| What the page keeps over the reload | place, lesson or practice, both lengths, and what the places keep while the page is open: the course with its capitals, the kind in Repeat, the period, kind and number in Statistics; in `sessionStorage` under a name with the number of its form; read once and deleted | no typing data; ends with the tab; an unknown form is skipped | the address of the page; the settings file of the page: they would outlive the reload |
| Results or a review on the screen | wait until they are left or nothing was touched for a minute | the user may still read them; they stay in Statistics | never reload over them: a page left open would stay old |

### Files

All under `~/.local/share/typetrainer/service/`: `typetrainer` (the program that runs), `typetrainer.previous`, `failed-update.json`, `log.txt` (what the trainer prints; emptied at each start by a command). The job file is `~/Library/LaunchAgents/typetrainer.plist`. `service off` unloads the job and deletes the job file and this folder; the journal and the settings are elsewhere.

A program file is written under another name and renamed, so a running copy is never changed.

### Program

Component `launcher`, a second feature `permanentrun` beside `serving`:

| Part | Names |
| --- | --- |
| Domain | `RunningTrainerValueObject` (version, typing), `FailedUpdateValueObject` (version, time, reason), `PermanentRunStateEnum` (off, on, silent) |
| Use cases | `TurnOnUseCase`, `TurnOffUseCase`, `UpdatePermanentRunUseCase`, `ShowPermanentRunUseCase` |
| Ports | `PermanentJobService` (is it on, start, stop), `ServiceProgramRepository` (install, take back, delete), `FailedUpdateRepository`, `RunLogRepository` (last lines, empty), `RunningTrainerService` (who answers at a port), `ClockService` (now, pause) |
| Secondary adapters | launchd through `launchctl`, files, HTTP through the code of the port probe, the system clock |
| Primary adapters | one command each, and one mapper for the texts of the mock |

`typing` is stamped by a layer around the calls of the other components: any `POST` but none of `GET`. On another system than macOS every command but `status` fails with "the permanent run needs macOS"; `status` says off.

`on` checks first, in this order: the settings, the system, the port. When its start fails, it unloads the job again, prints the last lines of the log and leaves the permanent run as it was: off, or on with the previous program.

### API

`StatusResponse` gets the required field `typing` (boolean). A page of 0.11 or older ignores a status it does not understand; its tests go on.

A new call `GET /api/version` answers `VersionResponse`: the required field `version` and nothing else, in every later version. The open page asks this call, not the status: a page refuses an answer with a field it does not know, and the status may grow.

### Page

- The page asks `GET /api/version` every 2 seconds, so it notices every later version, whatever the status says by then.
- `TypingSession` keeps the first version it heard and tells in its view `outdated`; it also tells whether a test is begun and not over, or a delivery still holds keys or an end, or a choice made on the page is not yet with the trainer.
- `app/use-new-version.ts` decides by the rules above, each time the version was asked, writes what is kept and reloads.
- `app/kept-place.ts` writes and reads what is kept; `usePage` starts from it: the session begins with that lesson, practice or length, or rests at that place, and the hooks of the places take their kept choices as first values.

### Release

`scripts/release.sh`, named as `release.command` in `.claude/kit.yaml` and run by `kit release` in a clean checkout of the released commit: build, tag, push the tag, GitHub release with generated notes, then `service update` of the program just built. A failed update does not fail the release, which is public by then; it prints the reason and the state command. The checks ran before the merge on the same code, so the script runs none.

### Test levels

Capability `trainer-server`. The program's scenarios are Gherkin from the slice level up.

| Scenario | Level |
| --- | --- |
| Turned on | unit, slice, E2E |
| After a login | integration (the job file asks launchd for a start at login); manual run by the agent: none, since a restart is the user's |
| After a crash | integration (the job file asks for a restart), E2E |
| Turned off | unit, slice, E2E |
| A trainer started by hand runs | unit, slice, E2E |
| Another program holds the port at turning on | unit, slice |
| Changed settings | unit, slice, E2E |
| Another system | unit, slice |
| New version released | unit, slice, E2E (the same version again: another process, the same link) |
| Released while the user types | unit, slice |
| New version does not start | unit, slice |
| Released while the permanent run is off | unit, slice, E2E |
| Work on a branch | integration (the installed program is a copy that later changes of the source file do not reach), E2E (a second trainer on another port; the running process stays) |
| On | slice, E2E |
| Off | slice, E2E |
| After a failed update | slice |
| After a later update that worked | slice |
| On but silent | unit, slice |
| Nothing under way | Vitest, Playwright |
| Same place after the reload | Vitest, Playwright |
| Test under way | Vitest, Playwright |
| Results on the screen | Vitest |
| Same version again | Vitest, Playwright |
| Page opened | Playwright (present test) |
| The trainer stopped while the page is open | Playwright (present test) |
| The trainer is back | Playwright (present test) |

The end-to-end scenarios of the permanent run use the real launchd, each with a name of its own, and unload their job at the end, also after a failure. They run only on macOS. In Playwright the other version comes from a changed answer to the status call.

## Risks / Trade-offs

- A page opened from 0.11.0 or earlier does not know the rule → the user reloads it once.
- The port is taken by another program after a login → launchd tries again every 10 s and the log grows by two lines each time; `service status` shows them.
- macOS tells the user once that a background item was added → expected, named in `README.md`.
- An end-to-end run that is killed leaves its job loaded until the next logout → its name holds the word `test`, its files are in a temporary folder.
