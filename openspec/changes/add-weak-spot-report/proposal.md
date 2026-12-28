## Why

Speed and accuracy alone do not say what to practise. The user needs to see which letters, letter combinations and words cause mistakes or slow them down. The mistake is often in the movement from one letter to the next, so single letters are not enough.

## What Changes

- The report after a test lists weak letters, combinations of 2, 3 and 4 letters, and words, by mistakes and by slowness.
- The report shows confusion pairs: which letter was expected, which was typed, how many times.
- The report shows presses that gave no letter at all where the journal can tell, since they look like a finger mistake.
- A spot is called weak only when there are enough samples; otherwise the report says that more tests are needed.
- Long pauses are left out of the time per letter; corrected mistakes still count.
- Weak spots use the recorded history, not only the last test; the report shows which of the two a number covers.

Current stage: PoC. Target stage: PoC.
Scope: the counting rules and the report after a test.
Acceptance bar: for a journal with known mistakes the report names exactly the expected weak spots and pairs, and the user can read it in a browser.
Out of scope: starting practice from the report, charts over time, advice in words.
Interface: web (the report after a test).

## Capabilities

### New Capabilities

- `weak-spots`: the counting rules, enough samples, pauses, letters, combinations, words, confusion pairs, the report.

## Impact

- Counting rules in the trainer component's core, an API for the report, the report screen.

## Kept apart

- `add-trainer-foundation`: records the data this change reads.
- `add-practice`: acts on the weak spots; it needs their definition first.

## Open points

- Smallest number of samples per kind of spot and the length of a long pause: proposed as settings, defaults chosen at design.
- How mistakes and slowness are joined into one order: proposed mistakes first, then slowness.

## Release

SemVer: MINOR — new capability.
Target version: 0.2.0.
