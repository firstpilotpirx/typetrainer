## Why

Knowing a weak spot does not fix it. The user wants to practise exactly the letters and combinations that fail, on real words, without choosing them by hand each time.

## What Changes

- Chosen practice: the user picks single letters, or frequent combinations of 2, 3 and 4 letters; a short warm-up on them alone, then real words that contain them.
- Weak-spot practice: one button; the program picks 2–3 weak spots and mixes words that contain them with ordinary words.
- A click on a weak letter, combination or word in the report starts practice for it.
- A weak spot that stays nearly free of mistakes for several days gives its place to the next one.
- Practice is recorded in the same journal with its mode, and its results are kept apart from normal tests.
- With too little data for weak spots, the button says so and offers a normal test.

Current stage: PoC. Target stage: MVP.
Scope: both practice modes, their start from the report, the choice of words for them.
Acceptance bar: a user goes from a test through its report to weak-spot practice in a browser, and the practised words contain the chosen spots.
Out of scope: training plans, reminders, games, invented words.
Interface: web (the choice of practice, the practice screen, the start from the report).

## Capabilities

### New Capabilities

- `practice`: chosen and weak-spot practice, warm-up, choice of words, when a spot is replaced.

### Modified Capabilities

- `weak-spots`: a spot in the report starts practice.

## Impact

- Choice of words in the trainer component's core, an API to start practice, the practice screens.

## Kept apart

- `add-weak-spot-report`: defines what a weak spot is; useful without practice.
- `add-progress-and-agent-access`: reads finished tests over time; it does not need practice.

## Open points

- Share of ordinary words in the mix: proposed about half, changeable in settings.
- Combinations with too few real words: proposed to allow repeats of those words within one practice.
- When a spot counts as learned: proposed 3 days with nearly no mistakes.

## Release

SemVer: MINOR — new capability.
Target version: 0.3.0.
