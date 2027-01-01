# Design

## Context

The page keeps what stands in every typed place (`typed` in `model/typing-state.ts`), but the screen gets only the look
of a place, so a wrong letter is known and not shown. Tests, practice and practice by steps share one typing screen.

## Goals / Non-Goals

**Goals:** the typed letter below the expected one while the mistake stands in the text.

**Non-Goals:** any change to the program, the journal, the counting or the results; a switch to turn it off.

## Decisions

| Question | Chosen | Why | Rejected |
| --- | --- | --- | --- |
| Where the wrong letter comes from | a pure function of the typing state beside `letterLook`, which gives the letter to show at a place or nothing; the shown test hands it to the screen as it hands `lookOf` | the state already holds it, so a removed or replaced mistake needs no rule of its own | a list of wrong letters kept apart: a second truth |
| Several wrong presses at one place | the one that stands there now | a place holds one letter; earlier ones were removed with Backspace | a row of letters: no room below one letter |
| Wrong space and Enter | `␣` and the `↵` in use | neither has a letter to show | nothing: the user would not see what was typed |
| How it is drawn | the letter's element names the typed one in `data-typed`, and its `::after`, placed absolutely under it, shows it; the rule is a named `@utility` in `main.css` as `stroke-dashed` is, since components may hold no arbitrary values | it takes no room, so no line moves; the text content of the screen stays the text to type, which the tests read | a nested element: its letter would become part of the text |
| The line of the cursor after a wrong letter | the current letter is positioned too, so its line is drawn over the wrong letter's background | a positioned letter is drawn over one that is not, and would hide the cursor | moving the letter below out of the wrong letter's element |
| Size | a theme token of 0.5625 of the typing size, counted from the theme variable and not from the element | as in the mock on a wide page, smaller on a narrow one, and the same under the smaller Enter sign | a fixed size: too wide on a narrow page |
| Space sign | the same element, scaled to 1.33 and moved up; one size token keeps the styles within their limit | at the letter's size it is hard to see; agreed in the mock | the letter's size |
| Corrected letters | no change: the underline stays and no letter stands below | the wrong letter is gone from the text | keeping the letter: it would cover the underline |

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `typing-test` | Wrong letter below the expected one | Vitest (model, screen), Playwright |
| `typing-test` | Several wrong letters in a row | Vitest (model) |
| `typing-test` | Removed mistake | Vitest (model), Playwright |
| `typing-test` | Another wrong letter at the same place | Vitest (model) |
| `typing-test` | Wrong space | Vitest (model), design test |
| `typing-test` | Wrong Enter | Vitest (model) |
| `typing-test` | Wrong letter in practice | Playwright, design test of practice by steps |

The program does not change, so there is no slice, component or program E2E test.

### Design pictures

The older pictures `typing-screen/typing-*` and `typing-screen/steps-*` show a mistake with no letter below it. The user
agreed on 2027-01-01 to replace them: by `mock/accepted-*.png` and by `mock/steps-*.png`, which is the older practice picture with the
letter added. The text of the accepted picture stands higher than on the page, which is centred by height, so its parts
are compared on their own, as the test of practice by steps does already.

## Interface mock

Agreed with the user on 2027-01-01: [mock](mock/index.tsx), pictures [dark](mock/accepted-dark.png), [light](mock/accepted-light.png).

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Place | below the expected letter | above it | the user accepts either; the corrected letters are marked below too |
| Look | small, in the red of the mistake | as large as the text | the expected text stays the main thing |
| Typed space | `␣` | no sign | the user sees what was pressed |

Practice by steps looks the same: [dark](mock/steps-dark.png), [light](mock/steps-light.png).

## Risks / Trade-offs

- [A letter with a tail comes close to a tall letter of the next line] → the line height of 60 px leaves room; the
  design tests show it.
- [Some users find the letters distracting] → out of scope; a switch can come later.
