## Why

Practice by mistakes only mixes words with a weak letter among ordinary ones, and practice of one letter begins with rows of that letter alone. The user is not led from the movement to the word, and nothing reacts to how a line went. The user wants the trainer to feed each mistake step by step, as courses do.

## What Changes

- Practice has two modes: Full practice, which offers everything as before, and My mistakes, where the trainer picks the worst mistakes itself: 2 letters, 2 combinations and 2 words, or 3 of one kind the user names.
- My mistakes leads every mistake through four steps: keys, combinations, words, mixed. A line with at least 96 % right letters opens the next step, one under 90 % goes a step back. The mistakes take turns, line by line.
- The typing screen shows the trained mistake, its step and how the last line went. The results show how far every mistake came.
- A weak spot chosen in the report or on the keyboard, and the button for the listed ones, start the same steps.

Current stage: PoC. Target stage: MVP.
Scope: letters, combinations, words, digits and symbols; the choice, the typing screen, the results, the journal.
Acceptance bar: the user starts My mistakes, sees each line follow from the line before, and reads at the end which mistakes passed all steps.
Out of scope: a plan of days (a mistake leaves the list by the rule of learned spots, as before); capital letters in the steps; own limits; a choice of row, hand or size among the mistakes.
Interface: web (the Practice page, the typing screen of this practice and its results); mock agreed: choice [dark](mock/choice-dark.png), [light](mock/choice-light.png); typing [dark](mock/typing-dark.png), [light](mock/typing-light.png); results [dark](mock/results-dark.png), [light](mock/results-light.png).

## Capabilities

### New Capabilities

- `mistake-practice`: practice that leads the user's worst mistakes from keys to words, line by line.

### Modified Capabilities

- `practice`: My mistakes and the practice started from the report go by steps.
- `weak-spots`, `keyboard-map`: the results of practice by steps show its mistakes instead of the weak spots and the keyboard.
- `key-journal`: the lines a practice by steps grows by are recorded.

## Impact

- New calls for the choice, the start and the next line; the keys and the results grow by optional fields. Every older call stays.
- The journal gets a new kind of line, which older versions of the trainer skip.
- The user agreed that the older pictures of the Practice page (letters, symbols, mistakes) are replaced.

## Open points

None.

## Release

SemVer: MINOR — new capability.
Target version: 0.8.0.
