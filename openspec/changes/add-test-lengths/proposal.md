## Why

A normal test lasts 60 or 120 seconds. The user wants a shorter one for a quick warm-up, longer ones for endurance, and a length of their own.

## What Changes

- The choice of length holds 30 s, 1 min, 2 min, 3 min, 4 min, 5 min and Custom; 1 min stays the default.
- Custom opens a small field for whole seconds, 10 to 300; Enter takes the length, Escape closes the field, a wrong value is named beside it.
- Keys typed in that field are never part of a test and never reach the journal.
- From one minute up the time left is shown as minutes and seconds.
- Tests recorded with 60 or 120 seconds keep their results.
- The last time under the chart of the results is no longer cut off for a test of 100 seconds or more.

Current stage: PoC. Target stage: PoC.
Scope: the lengths of the normal test, their choice and the time shown.
Acceptance bar: in a browser the user runs a test of 30 seconds and one of a custom length, and the results cover exactly that time.
Out of scope: remembering the chosen length after a reload, lengths by number of words.
Interface: web (the choice of length and the time left on the typing screen); mock agreed: [dark](mock/accepted-dark.png), [light](mock/accepted-light.png).

## Capabilities

### Modified Capabilities

- `typing-test`: the lengths of a test and how the time left is shown.

## Impact

- The test length in the typing component's core, the limits in the API and its generated schemas, the choice of length on the typing screen.

## Kept apart

- `add-weak-spot-report`: counts mistakes from finished tests of any length.
- `add-practice`: another screen with its own choice of what to type.
- `add-progress-and-agent-access`: reads finished tests over time.

## Open points

- none

## Release

SemVer: MINOR — new lengths and a custom one.
Target version: 0.2.0.
