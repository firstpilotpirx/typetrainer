## Why

The user wants to see whether practice helps over days and months, and wants an agent to start the trainer and read the results. Both need the same numbers over time. An agent that reads the raw journal by itself could count differently from the page.

## What Changes

- A Statistics page the user can open at any time, not only after a test.
- Progress on it for a day, a week, a month, a year and all time; overall, per letter, per combination and per word.
- The user picks what the progress shows: speed, accuracy or consistency.
- Three tables, letters, combinations (2 to 5 letters) and words: the accuracy in percent and the speed of each one in the chosen period, so the weak ones are seen at once.
- Progress uses normal tests only; practice is shown apart, since it is harder.
- A command prints the same statistics as JSON for a chosen period, so an agent can read them; it works with the server stopped.
- An agent skill: on a phrase such as "open the trainer" the agent starts the server and opens the page; on a question about progress it reads the statistics and says what to practise.
- The page and the command always give the same number for the same period.

Current stage: PoC. Target stage: MVP.
Scope: statistics over time, the statistics command, the agent skill.
Acceptance bar: for a made-up journal of several months the page and the command show the same expected numbers; an agent opens the trainer and answers a question about progress from the command.
Out of scope: sending data anywhere, comparing users, changing the journal from the command.
Interface: web (the progress screen), CLI/TUI (the statistics command).

## Capabilities

### New Capabilities

- `progress-statistics`: periods, what is counted, the progress screen.
- `agent-access`: the statistics command and the agent skill.

## Impact

- Statistics in the trainer component's core, a command of the program, the progress screen, `skills/typetrainer/SKILL.md`.

## Kept apart

- `add-weak-spot-report`: one test and its weak spots; this change adds time.
- `add-practice`: starts exercises; it does not need progress charts.

## Open points

- Look of the Statistics page: a mock is agreed with the user before design.
- Speed of one letter, combination or word: proposed as words per minute counted from the time between the key before it and its last letter.
- Speed on a journal of several years: proposed to count from the journal each time and add a rebuildable summary file only if a measurement shows it is slow.
- When a day starts: proposed local midnight.

## Release

SemVer: MINOR — new capability.
Target version: 0.6.0.
