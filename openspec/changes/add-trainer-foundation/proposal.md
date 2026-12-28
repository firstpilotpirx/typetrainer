## Why

The repository holds only requirements. The first version must already be a trainer: a program that starts with one command and gives a real typing test that remembers every key. Popular trainers either use invented words or forget the details once the test ends, so a weak place cannot be found later. A full record from the first day lets any later report cover old tests too.

## What Changes

- One command starts the trainer: the program serves the page on this computer and prints its link; no Node.js is needed to run it.
- The page opens in the browser on the typing test and works offline; when the program does not answer, the page says so and how to start it.
- Settings are read from one YAML file outside the repository; a missing file means defaults, a wrong value is named in the error with the way to fix it.
- By default only this computer can open the page; a setting opens it to the local network.
- A second start finds the running trainer and prints its link instead of failing.
- A normal test of 60 or 120 seconds on random real English words; the clock starts with the first key.
- Several thousand frequent words, none invented; words of recent tests are avoided while others are available. The word list is a replaceable file.
- The screen shows only the time and the text: right, wrong, corrected and current letters. No on-screen keyboard.
- Mistakes can be corrected with Backspace; a corrected mistake still counts as a mistake.
- Every key press and release inside the test is recorded: time, expected letter, typed letter, word, position, test, mode, correction.
- The journal is a file on disk that only grows; a test cut short by a closed page or a stopped program keeps what was typed and counts as unfinished.
- After a test the page shows speed, accuracy, consistency and the speed during the test.
- A new test starts from the keyboard, without the mouse.
- The page's data types are generated from the program's API, so the two parts cannot drift apart.
- One local command runs every check of the Rust and React stacks. No remote runner.
- The README explains install, run and test.

Current stage: idea. Target stage: PoC.
Scope: the program and page, settings, the normal test, the word list, the journal, the basic results, the API chain, the local checks, the README.
Acceptance bar: one command starts the built program; with the network off a user finishes a test in a browser and sees speed, accuracy and consistency; after a restart the journal still holds every key of it; the full local check passes and every check is shown to fail on a broken example.
Out of scope: weak spots, practice, charts over time, the agent skill, other languages, digits and punctuation, installers for other systems.
Interface: web (the test and result screens), CLI/TUI (the start command, its link and errors); mock agreed: [mock](mock/trainer.tsx).

## Capabilities

### New Capabilities

- `trainer-server`: start with one command, serve the page, reuse a running trainer, who may open the page.
- `trainer-settings`: the settings file, its defaults and its errors.
- `typing-test`: length, typing, corrections, the end of a test, the basic results.
- `word-list`: the words, their source, how words are chosen and repeats avoided.
- `key-journal`: what is recorded, where, and what survives a stop.

## Impact

- New `app/app/` (Cargo workspace), `app/e2e/`, `frontend/frontend/` (React app), `frontend/e2e/`, `api/`, `scripts/`, `metrics/`, `justfile`.
- The word list with its source and licence named in the repository.
- `README.md`, `AGENTS.md`: commands and layout as built.

## Kept apart

The user asked for a backlog of separate tasks, each usable on its own:

- `add-weak-spot-report`: analysis of the journal; it needs recorded tests first.
- `add-practice`: needs weak spots first.
- `add-progress-and-agent-access`: needs the counting rules first.

`add-typing-test` is folded into this change: a program without a test gives the user nothing.

## Settled points

- Settings live in `~/.config/typetrainer/config.yaml`; the journal lives in `~/.local/share/typetrainer/`, changeable in the settings.
- The page has one fixed default port, 4747, changeable in the settings, so a bookmark keeps working.
- Words typed in the last 10 tests count as recent.
- Practice and Progress appear in the page's menu with the changes that build them.

## Release

SemVer: MINOR — the first runnable version.
Target version: 0.1.0.
