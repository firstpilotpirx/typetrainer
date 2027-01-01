## Why

The journal keeps every key, but the user never sees it: not what had to be typed, what was typed instead, or what was erased and corrected. The statistics show how each letter goes, but not whether the weak ones get learned. The user wants to see both, and the progress of the weak ones from day to day and month to month.

## What Changes

- A review of every finished test and practice: its text with each mistake marked, and a list of the mistakes: what was expected, what was typed, what was erased and how it ended.
- Numbers of correction for a test and for a period: mistakes, how many were corrected, how many stayed, how many letters were erased, and the time corrections took.
- A list of the tests of a period on the Statistics page; a click opens the review of one, also of an old one. The results of a test just typed link to its review.
- Progress of the weak spots on the Statistics page, for letters, combinations and words apart: how many are weak, how many were learned and how many are new in the period, a line of the number of weak ones over time, and every one of them with its share of right ones then and now.
- The statistics command prints the progress of the weak spots and the numbers of correction as JSON.
- Everything is counted from the journal again each time, so tests typed before this version count too.

Current stage: PoC. Target stage: MVP.
Scope: the review, the numbers of correction, the progress of the weak spots, the command.
Acceptance bar: for a made-up journal of several months the user opens an old test and sees each slip and its correction, and reads which weak letters and words were learned in the month; the page and the command show the same numbers.
Out of scope: a replay of a test in real time; unfinished tests in the list; digits and symbols and slow spots in the progress of the weak ones; changing or deleting the journal; a new format of the journal.
Interface: web (the Statistics page, the results of a test, the review of a test), CLI/TUI (the statistics command, JSON only); mock agreed: [mock](mock/index.tsx): weak spots [dark](mock/weak-dark.png), [light](mock/weak-light.png); history [dark](mock/history-dark.png), [light](mock/history-light.png); review [dark](mock/review-dark.png), [light](mock/review-light.png).

## Capabilities

### New Capabilities

- `key-review`: the review of a test key by key, the numbers of correction, the list of tests.
- `weak-progress`: how the weak letters, combinations and words get learned over time.

### Modified Capabilities

- `progress-statistics`: the page has three views; tests and practice stay apart except for the weak spots.
- `agent-access`: the command prints the new numbers.

## Impact

- New counting in the typing component's core, new calls beside the old ones, a new option of the command, the Statistics page and the results, `skills/typetrainer/SKILL.md`, `docs/product/requirements.md`.
- The journal and every older call stay as they are.

## Open points

None.

## Release

SemVer: MINOR — new capability.
Target version: 0.10.0.
