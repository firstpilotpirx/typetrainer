## Context

The program and the page each hold the two lengths 60 and 120 as a closed list. The journal stores the length of a test in seconds, so a new length needs no new field.

## Goals / Non-Goals

**Goals:** any whole length from 10 to 300 seconds, six of them one click away; no key of the length field in a test.

**Non-Goals:** remembering the choice after a reload; lengths by words.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Length in the core | a value object `TestLengthValueObject` that holds whole seconds from 10 to 300, instead of `TestLengthEnum` | a custom length has no name of its own | more enum members: cannot hold a custom length |
| Which lengths the program accepts | the whole range; the six ready ones are known to the page only | they are a shortcut of the screen, not a rule | a list in the API: two places to keep equal |
| Default | the page asks for 60 seconds | as before | none |
| Text of a long test | 5 words per second as before: 1500 words for 5 minutes, below the 5000 of the list | no repeats inside a test | adding words during a test |
| Time left | seconds below 60, else `m:ss` | the user reads "2 min" on the button and "2:00" on the clock | seconds everywhere: 300 is hard to read |
| Name of a custom choice | the Custom button shows the chosen length: `45 s`, `1:30` | the choice stays visible when the field is closed | a second label |
| Keys of the field | the page's key listener leaves out every event whose target is a text field; a key pressed in the field and released after it closed is left out too | the session never sees them, so neither the clock nor the journal does | a flag in the session |

- The API limits of `seconds` become minimum 10, maximum 300, with no step; the generated schemas follow.
- A refused length answers 400 with the allowed range in `message`; the page checks the same range before it asks.
- `POST /api/timed-tests` takes every length; `POST /api/tests` stays as version 0.1 had it (60 or 120 seconds), so no caller of it breaks (R-171).
- Tab inside the open field moves the focus and gives no new test; Escape closes the field and gives the focus back to the test.
- The field also closes, with no change of the length, when it loses the focus.
- The field opens with the present length selected, so typing replaces it.
- The last time under the chart of the results keeps a distance from the edge that grows with its digits.
- The design test compares only the lengths and the field with the agreed pictures: their clock and text use other fonts and sizes. The older typing pictures are moved by the height the field row takes.
- The clock's label becomes "Time left".
- After a length is taken the field loses the focus, so the next key is a letter of the test.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `typing-test` | Clock waits for the first letter | Playwright |
| `typing-test` | Time is over | Playwright |
| `typing-test` | Longer test | unit, Playwright |
| `typing-test` | Own length | unit, Playwright |
| `typing-test` | Wrong own length | unit, Vitest |
| `typing-test` | Entering a length is not typing | Playwright |
| `typing-test` | Right and wrong letters | Vitest, Playwright |
| `typing-test` | Corrected letter | Vitest, Playwright |
| `typing-test` | Time left in a long test | Vitest, Playwright |

The scenarios that do not change keep their tests; the tests that name the button "120 s" or read the clock as "60" or "120" follow the new texts.

## Interface mock

The choice of length, agreed with the user, [dark](mock/accepted-dark.png) and [light](mock/accepted-light.png): six lengths, Custom with its field, the time in minutes.

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Longest length | 5 minutes, ready or custom | 10 minutes, custom up to 60 | "up to 5 min" |
| Names | 30 s, then minutes from 1 min | 60 s, 120 s | "better use for 60 sec 1min and next" |
| Custom field | seconds only | a switch between seconds and minutes | up to 300 one unit is enough |

## Risks / Trade-offs

- [The six buttons do not fit a narrow page] → the row wraps under the clock; the page width test covers 375 px.
- [A journal line with a length outside the range] → skipped and counted like any line that does not parse, as before.
