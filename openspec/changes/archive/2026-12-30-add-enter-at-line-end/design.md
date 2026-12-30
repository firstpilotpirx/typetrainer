## Context

The page cuts the text into lines of at most 44 letters itself; every word is followed by a place for the space. A press of Enter is recorded as `Other`, a key that gives no letter.

## Goals / Non-Goals

**Goals:** Enter at the end of a line as an option, judged and recorded like any letter.

**Non-Goals:** Enter as something to practise; a settings page.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| How Enter is recorded | the one letter `↵` (U+21B5) as `expected` and `typed` | it is one letter for every rule that exists: judging, speed, accuracy, mixed up pairs; no call, field or limit changes (R-171) | the name `Enter` in the key names: widens a limit of a call; a line break: refused today as a control character |
| Where the text gets it | on the page, which cuts the lines: with the switch on, the last place of each line is `↵` instead of the space | only the page knows where a line ends | the trainer: it would have to know the width of a line |
| Enter with the switch off | stays `Other`, as before | nothing changes for who does not use it | a wrong letter |
| Enter inside a line with the switch on | a wrong letter | like a space inside a word | ignored |
| Weak spots | `↵` is left out like the space; it stays in the mixed up pairs, shown as "Enter" | it stands on no list of symbols to practise | a symbol of its own |
| Where the choice is kept | `page-settings.yaml` in the journal's folder, written by the program | "settings in YAML, outside the repository" (`docs/product/requirements.md`); the same in every browser and on every port | the storage of the browser: against that decision; the settings file: it is the user's own, and the program would lose its comments when writing |
| When the file cannot be read or written | without a file, or with one that cannot be read, the switch is off and the program logs a warning; when it cannot be written, the switch works until the page is loaded again | typing must not depend on it | refusing to start |
| Changing the switch | the same words, the clock waits; the switch gives up the focus, so the next key is typed | a new text is not needed, the words do not change | a new text, as after a new length |

### API

| Call | Body | Answer |
| --- | --- | --- |
| `GET /api/page-settings` | none | `enter_at_line_end`: yes or no |
| `PUT /api/page-settings` | `enter_at_line_end` | 204; 500 when the file cannot be written |

No call that exists changes. The program already takes `↵` in its calls and in the journal, counts it like any letter and finds no weak spot in it; tests now hold that. The two calls belong to the typing component, which knows the journal's folder: one use case each, a repository port and its adapter for the file.

### Page

- The switch of capital letters becomes a shared part and is used here too.
- A kept choice that arrives after the first letter holds from the next text; a choice a silent trainer missed is sent again when it answers.
- The hint and the gap above the text keep the size of the older agreed pictures, which differ slightly from this mock.
- The size limits of the built page stay; the switch and the sign reuse the classes in use.
- The screen is centred by height, so the switch stands under the hint without taking height and nothing moves: the agreed pictures of the typing screen without it stay valid for their area.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `typing-test` | Enter moves to the next line | Vitest, Playwright |
| `typing-test` | Space instead of Enter | Vitest |
| `typing-test` | Enter inside a line | Vitest |
| `typing-test` | Switch is off | Vitest |
| `typing-test` | Results with Enter | slice |
| `typing-test` | Switching before typing | Vitest |
| `typing-test` | Hidden while typing | Vitest |
| `typing-test` | Kept after a restart | component, real folder, Vitest, Playwright |
| `trainer-settings` | First start | slice, component |
| `trainer-settings` | Changed on the page | component, real folder |
| `trainer-settings` | File of page choices is damaged | component, real folder |
| `trainer-settings` | Choice cannot be kept | slice, Vitest |
| `key-journal` | Recorded Enter | component, real folder, Playwright |
| `key-journal` | Enter is no weak spot | unit, component, Vitest |

## Interface mock

Agreed with the user: before typing [dark](mock/enter-before-dark.png), [light](mock/enter-before-light.png); while typing [dark](mock/enter-typing-dark.png), [light](mock/enter-typing-light.png).

| What | Chosen | Why |
| --- | --- | --- |
| Place of the switch | under the hint, centred, with its name | it is set once and stays out of the way of the text |
| Sign | a smaller ↵ in the colour of the coming letters, with the looks of a letter when typed | shows where Enter is needed |

## Risks / Trade-offs

- [Two open pages can hold different choices] → each keeps its own until it is loaded again; the last change is kept.
