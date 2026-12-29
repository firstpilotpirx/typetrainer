## Why

A normal test mixes everything. The user wants to train one thing at a time: letters by row or hand, letter combinations of a chosen size, words, numbers or symbols, with capital letters now and then, and to pick which.

## What Changes

- A Practice page with a choice of what to train: Letters, Combinations, Words, Numbers or Symbols.
- Letters: all, top row, home row, bottom row, left hand, right hand.
- Combinations: the most frequent ones of 2, 3, 4 and 5 letters, counted from the word list.
- Words: all, short (up to 4 letters), medium (5 to 7), long (8 and more).
- Numbers: all, left hand (1 to 5), right hand (6 to 0).
- Symbols: all, punctuation, brackets, signs; in real words, where writing uses them.
- Capitals: a switch for letters, combinations and words, off by default; when on, about every third word begins with a capital letter.
- Random practice: a random text from the chosen group; a click on single letters, combinations, digits or symbols trains only those.
- Letters, combinations and symbols start with a short warm-up on them alone, then real words that contain them. Where the list has no word of these letters only (the bottom row), the words that hold most of them come instead.
- Practice has the lengths, the keys and the results of a normal test.
- Practice is recorded in the same journal with its mode and what was trained, and its results are kept apart from normal tests.

Current stage: PoC. Target stage: PoC.
Scope: the Practice page and random practice.
Acceptance bar: in a browser the user picks each group and types a text that holds only what the group promises.
Out of scope: picking by mistakes (`add-weak-spot-report`), training plans, games, invented words.
Interface: web (the Practice page); mock agreed: two choices, what to train and how to pick, [dark](mock/practice-random-dark.png), [light](mock/practice-random-light.png); numbers and symbols, [dark](mock/practice-symbols-dark.png), [light](mock/practice-symbols-light.png); capitals, [dark](mock/practice-capitals-dark.png), [light](mock/practice-capitals-light.png); the design stage starts from it.

## Capabilities

### New Capabilities

- `practice`: what can be trained, the groups, the warm-up, the choice of words.

### Modified Capabilities

- `key-journal`: a test of another mode names its mode and what was trained.

## Impact

- Choice of words in the typing component's core, an optional field in the calls that start and record a test, a call that lists the groups, the Practice page, the menu; `docs/product/requirements.md` no longer leaves out digits and punctuation.

## Kept apart

- `add-test-lengths`: the lengths of the normal test; practice takes them over.
- `add-weak-spot-report`: counts mistakes and adds My mistakes to this page.
- `add-progress-and-agent-access`: reads finished tests over time.

## Open points

None: the warm-up takes a fifth of the text, at most 20 groups, and random practice holds no ordinary words beside the trained ones.

## Release

SemVer: MINOR — new capability.
Target version: 0.3.0.
