## Why

Speed and accuracy alone do not say what to practise. The user needs to see which letters, letter combinations and words cause mistakes or slow them down. The mistake is often in the movement from one letter to the next, so single letters are not enough. Knowing a weak spot does not fix it: the user wants practice fitted to their own mistakes, to become more accurate.

## What Changes

- The report after a test lists weak letters, combinations of 2 to 5 letters, and words, by mistakes and by slowness.
- The report shows confusion pairs: which letter was expected, which was typed, how many times.
- The report shows presses that gave no letter at all where the journal can tell, since they look like a finger mistake.
- A spot is called weak only when there are enough samples; otherwise the report says that more tests are needed.
- Long pauses are left out of the time per letter; corrected mistakes still count.
- My mistakes on the Practice page, beside Random, for letters, combinations of 2 to 5 letters and words, in every group: the program takes the user's weak spots of that group, the worst first, and mixes words that contain them with ordinary words.
- The next practice picks again, so the choice follows new mistakes; a spot that stays nearly free of mistakes for several days gives its place to the next one.
- A group with too few samples or no mistakes says so.
- A click on a weak letter, combination or word in the report starts practice for it.
- Weak spots use the recorded history, not only the last test; the report shows which of the two a number covers.

Current stage: PoC. Target stage: MVP.
Scope: the counting rules, the report after a test and practice by mistakes.
Acceptance bar: for a journal with known mistakes the report names exactly the expected weak spots and pairs, and in a browser the user goes from a test through its report to practice whose words contain those spots.
Out of scope: charts over time, advice in words.
Interface: web (the report after a test, My mistakes on the Practice page); the mock of My mistakes agreed, the report not yet: [dark](mock/practice-mistakes-dark.png), [light](mock/practice-mistakes-light.png); the design stage starts from it.

## Capabilities

### New Capabilities

- `weak-spots`: the counting rules, enough samples, pauses, letters, combinations, words, confusion pairs, the report.

### Modified Capabilities

- `practice`: practice by mistakes, when a spot is replaced, start from the report.

## Impact

- Counting rules in the trainer component's core, an API for the report, the report screen, the choice of words of practice.

## Kept apart

- `add-trainer-foundation`: records the data this change reads.
- `add-practice`: random practice works without counting mistakes and comes first.
- `add-test-lengths`: the lengths of a test do not change how mistakes are counted.

## Open points

- Smallest number of samples per kind of spot and the length of a long pause: proposed as settings, defaults chosen at design.
- How mistakes and slowness are joined into one order: proposed mistakes first, then slowness.
- Share of ordinary words in practice by mistakes: proposed about half, changeable in settings.
- When a spot counts as learned: proposed 3 days with nearly no mistakes.

## Release

SemVer: MINOR — new capability.
Target version: 0.4.0.
