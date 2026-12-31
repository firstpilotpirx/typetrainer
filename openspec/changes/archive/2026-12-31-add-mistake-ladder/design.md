## Context

A text is made once, at the start, and the journal's first line of a test holds all its words. The page sends the keys about once a second; the program holds the keys of running tests in memory and rebuilds them from the journal at a start. Practice of one letter begins with rows of that letter. The built script has 79,826 of 88,000 bytes, the style 3,882 of 4,000.

Research read before this change: spread and mixed training is remembered better than the same thing in rows; no source proves these exact limits. They are the project's own and stand in one place.

## Goals / Non-Goals

**Goals:** each line follows from how the last line of that mistake went; the counting stays in the program.

**Non-Goals:** a calendar of repetitions; tuning the limits by the user.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Who decides the next line | the program, asked by the page when a line ends | counting rules live in the core, never in the page (`CLAUDE.md`) | the page: rules twice |
| What the program decides from | the keys in its history | they are there already, also after a restart | shares sent by the page |
| Lines ahead | 3 at the start, one more for every finished line | the user never waits for a call; with 3 or more mistakes the turn hides the delay | one line ahead: a slow answer stops the typing |
| One or two mistakes only | lines ahead may be of a step already left; they never take a step back from a mistake | at least two lines per step does no harm | hiding lines ahead |
| Result of a line | the share of its places right at the first try, the whole line; a row of wrong letters is one mistake, its later letters count not at all | a line holds few letters of the mistake itself; one slip in 40 passes, two do not | the share of the mistake alone |
| End of the round | passed mistakes leave; when all passed, mixed lines go on | the chosen time holds | ending early |
| Where the added lines are kept | an own line of the journal, written before the page gets the text | the journal only grows, and the results can be counted again | rewriting the first line |
| Practice or test | the start of a test names a choice or steps; both are practice | "no practice" would count as a normal test in progress and statistics | a practice choice made up for mixed kinds |
| Size and wording of keys and pieces | they count like the warm-up does today: letters always, combinations and words only when the word list holds them | one rule for all texts | leaving them out |
| Capital letters | not in the steps | the agreed mock has no switch for them; full practice keeps it | a third switch |
| Length | an own length on the page, 5 minutes at first | six mistakes of four lines take about that long; a test keeps its length | the length of the tests |

### API

Only new calls and optional fields; nothing is removed, renamed or narrowed. The older ways `by: mistakes` and `GET /api/practice/mistakes` stay as they are.

| Call | Content |
| --- | --- |
| `GET /api/mistake-practice` | for `all`, `letters`, `combinations`, `words`, `numbers`, `symbols`: the state of the list and its mistakes (`what`, `name`, `right`), in the order to show |
| `POST /api/mistake-practice` | in: `seconds`, and either `of` (one of the six) or `spots` (`what`, `name`; from the report); out: `id`, `seconds`, `spots`, all picked mistakes in the order of their turns, and `lines`, the first 3. Nothing to train answers like practice of a group without mistakes does now |
| `POST /api/tests/{id}/lines` | in: `have`, how many lines the page holds; out: the line after them and `last_right`, the share of the last finished line. The same `have` gives the same line. A test without steps is refused |
| `POST /api/tests/{id}/keys` | `start` takes an optional `steps` (`spots` and `lines`) instead of `practice`; its `words` stay the words of all these lines |
| `POST /api/tests/{id}/finish`, `GET /api/tests/{id}/results` | an optional `trained`: `what`, `name`, `first_right`, `last_right`, `step`, `passed`; only for practice by steps |

A line is `what`, `name`, `step` (`keys`, `combinations`, `words`, `mixed`) and `words`. The page sends the keys that wait before it asks for a line, so the program knows the finished one.

The journal: `test_started` gets an optional `steps` with `spots`, every picked mistake in the order of the turns, and `lines` (mode `practice`, without `practice`); a new line `line_added` holds `test`, `what`, `name`, `step` and `words`. The text of a test is the words of its start and of the lines added, in this order. An older version of the trainer skips lines it does not know, so it does not see such practice; § Older version says what the released 0.7.0 does with it.

### Older version

The released 0.7.0 was run on a made-up journal with one normal test and one practice by steps of 5 added lines:

| What | 0.7.0 |
| --- | --- |
| The start with `steps` and each `line_added` | skipped; a warning at every start and `stats` counts them ("6 lines of the journal cannot be read and are skipped") |
| The keys and the end of such practice | left out: they belong to no test it knows; practice statistics and weak spots lack them, its results answer 404 |
| Normal tests | counted as before |
| The file | stays byte for byte; new tests are added after it |
| 0.8.0 started again afterwards | sees the practice, its results and the test typed in 0.7.0 |

### Core

A folder `ladder` in the core beside `practice`: the pick of the mistakes, the step after a line (limits 96 and 90 in one policy), the turn, the words of a line for a mistake and a step, the summary for the results. The words reuse the catalogue, the numbers and the places of symbols of `practice`.

### Page

- The Practice page has one switch for the mode and, for My mistakes, one for the kind; the mode, the kind and the choice of full practice are kept while the page is open.
- The typing session takes a text that grows: a line of the trainer is a line on the screen, also with Enter at its end. The place of the cursor and the letters typed stay when a line is added.
- When a line ends the session sends the waiting keys and asks for a line. A silent trainer is asked again when it answers; until then the user types the lines at hand.
- The four steps take the place of the lengths once the user types; before that the lengths stand there.
- The results of practice by steps show the trained mistakes in place of the weak spots and the keyboard. "Practise again" and Tab start anew with the same wish: the picked kinds, or the spots of the report.
- The steps are drawn by an own small part made from styles in use, since the style has 118 bytes left; the limit is not raised.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `mistake-practice` | All kinds | unit, slice, Vitest |
| `mistake-practice` | One kind | slice, Vitest |
| `mistake-practice` | Overlapping combinations | unit, slice |
| `mistake-practice` | No samples yet | slice, Vitest |
| `mistake-practice` | No mistakes now | slice, Vitest |
| `mistake-practice` | Width of a line | unit |
| `mistake-practice` | Steps of a letter | unit, slice |
| `mistake-practice` | Steps of a combination | unit, slice |
| `mistake-practice` | Steps of a word | unit, slice |
| `mistake-practice` | Steps of a digit | unit, slice |
| `mistake-practice` | Steps of a symbol | unit, slice |
| `mistake-practice` | Line typed well | unit, slice, Playwright |
| `mistake-practice` | Line typed badly | unit, slice |
| `mistake-practice` | Line typed fairly | unit, slice |
| `mistake-practice` | Corrected letter | unit, slice |
| `mistake-practice` | Skipped letter | unit, slice |
| `mistake-practice` | Turns | unit, slice |
| `mistake-practice` | Passed mistake | unit, slice |
| `mistake-practice` | All passed before the end | unit, slice |
| `mistake-practice` | Lines ahead | slice, Vitest |
| `mistake-practice` | Trainer stops during practice | component, real folder, Vitest |
| `mistake-practice` | Step on the screen | Vitest, Playwright |
| `mistake-practice` | Last line | Vitest, Playwright |
| `mistake-practice` | Length of practice | Vitest |
| `mistake-practice` | Passed and stopped | unit, slice, Vitest |
| `mistake-practice` | Mistake without a finished line | unit, slice |
| `mistake-practice` | Practise again | slice, Vitest |
| `practice` | Two modes | Vitest, Playwright |
| `practice` | Mistakes of a group | slice |
| `practice` | The next text follows new mistakes | slice, Vitest |
| `practice` | Words with the mistakes | slice |
| `practice` | Numbers with the mistakes | slice |
| `practice` | Too few samples | slice |
| `practice` | No mistakes in a group | slice |
| `practice` | One spot of the report | slice, Vitest |
| `practice` | All listed spots | slice, Vitest |
| `practice` | Steps from the report | slice |
| `key-journal` | Recorded lines | slice, component |
| `key-journal` | Counted after a restart | component, real folder |
| `key-journal` | No normal test | slice |

The scenarios of the other changed requirements keep their tests:

| Capability | Scenario | Level |
| --- | --- | --- |
| `practice` | New practice text | Playwright |
| `practice` | Back to the choice | Playwright |
| `practice` | Practice leaves tests alone | unit, slice |
| `practice` | Combinations of a group | unit, slice |
| `practice` | Numbers of the left hand | unit, slice |
| `practice` | Brackets | unit, slice, Playwright |
| `practice` | Capitals on | unit, slice |
| `practice` | Small letter for a capital one | Vitest |
| `practice` | No capitals for numbers and symbols | slice, Vitest |
| `weak-spots` | Report after a test | Vitest, Playwright |
| `weak-spots` | Report after a restart | component, real folder |
| `weak-spots` | Weak spots cannot be loaded | Vitest |
| `keyboard-map` | Keyboard of a period | Vitest, Playwright |
| `keyboard-map` | Letter with too few samples | slice, Vitest |
| `keyboard-map` | Nothing to show yet | slice, Vitest |
| `keyboard-map` | Same share as the weak spot | unit, slice |
| `keyboard-map` | Keyboard of this test | unit, slice, Vitest |
| `keyboard-map` | Practice from the keyboard | Vitest, Playwright |
| `key-journal` | Recorded practice | component, real folder |
| `key-journal` | Journal of an older version | component, real folder |
| `key-journal` | Recorded practice by mistakes | component, real folder |
| `key-journal` | Trainer started again before practice is typed | component, real folder, Vitest |

## Interface mock

Agreed with the user in a form: "Да, делай". Choice [dark](mock/choice-dark.png), [light](mock/choice-light.png); typing [dark](mock/typing-dark.png), [light](mock/typing-light.png); results [dark](mock/results-dark.png), [light](mock/results-light.png); the clickable page is `mock/index.tsx`.

| What | Chosen | Why |
| --- | --- | --- |
| Modes | Full practice and My mistakes, on top of the page | the user: one mode for full practice, one for mistakes |
| Order | keys, combinations, words, mixed | the user agreed to this order in the chat |
| My mistakes | one switch for the kind; no row, hand or size | the trainer picks; the user agreed to the loss |

The user agreed in the same form to replace the older pictures of the Practice page (`letters`, `symbols`, `mistakes`). Full practice keeps its look but for the switch of the mode, which moves to the top.

## Risks / Trade-offs

- [The trainer is silent for longer than two lines] → the user waits at the end of the text while the clock runs; nothing typed is lost.
- [Older versions do not see practice by steps] → said in the release notes; the file itself is never changed.
- [The limits are not proven] → they stand in one policy and are easy to change.
