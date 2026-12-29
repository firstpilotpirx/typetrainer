## Why

The core of the trainer is a test on real words that remembers every key. Popular trainers either use many invented words or forget the details once the test ends, so a weak place cannot be found later. A full record from the first day lets any later report cover old tests too.

## What Changes

- A normal test of 60 or 120 seconds on random real English words; the clock starts with the first key.
- About 5000 frequent words, none invented; words of recent tests are avoided while others are available. The word list is a replaceable file.
- The screen shows only the text and its letters: right, wrong, corrected and current. No on-screen keyboard.
- Mistakes can be corrected with Backspace; a corrected mistake still counts as a mistake.
- Every key press and release inside the trainer is recorded: time, expected letter, typed letter, word, position, test, mode, correction.
- The journal is a file on disk that only grows; a test cut short by a closed page or a stopped program keeps what was typed so far and is marked unfinished.
- After a test the page shows speed, accuracy and consistency.
- A new test starts from the keyboard, without the mouse.

Current stage: PoC. Target stage: PoC.
Scope: the normal test, the word list, the journal, the three basic results.
Acceptance bar: a user finishes a test in a browser, sees speed, accuracy and consistency, and after a restart the journal still holds every key of it.
Out of scope: weak spots, practice, charts over time, languages other than English, digits and punctuation.
Interface: web (the test screen and the result screen).

## Capabilities

### New Capabilities

- `typing-test`: length, words, typing, corrections, the end of a test, the basic results.
- `word-list`: the words, their source, how words are chosen and repeats avoided.
- `key-journal`: what is recorded, where, and what survives a stop.

## Impact

- A trainer component in `app/app/components/`, its API, the test and result screens in `frontend/frontend/`.
- The word list with its source and licence named in the repository.

## Kept apart

- `add-trainer-foundation`: the base program and checks; no typing feature.
- `add-weak-spot-report`: analysis of the journal; it needs recorded tests first.

## Open points

- Source of the word list: it must have a licence that allows a public repository; candidates are compared at design. Offensive words are removed.
- How many recent tests count as recent: proposed the last 10.
- Formula of speed and consistency: proposed the usual ones, 5 characters per word, and consistency from the spread of speed per second.

## Release

SemVer: MINOR — new capability.
Target version: 0.2.0.

## Absorbed by

`add-trainer-foundation`: the first version must already give a typing test, so the program and the test are built together.
