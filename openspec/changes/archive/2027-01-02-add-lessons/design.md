## Context

Practice by steps (the folder `ladder` of the core) already leads one named item from keys to mixed text, line by line, and keeps every line in the journal. Full practice makes a whole text at once. The page has one typing session for both. The style of the built page has little room under its limit of 4 kB, and the limits are not raised.

Research: TypingClub and typing.com order keys by row, the home row first, in units of short lessons; AgileFingers has modules of lessons for a few keys each, then summary lessons that join them, then common words; keybr opens letters one by one by speed; ngram-type makes lessons of 2, 3 and 4 letters and asks for an accuracy before the next. This design takes the rows, the summary lesson at the end of a part, and the accuracy, and leaves every lesson open.

## Goals / Non-Goals

**Goals:** one engine and one set of rules for every lesson and for Repeat; what is passed is counted from the journal.

**Non-Goals:** a calendar of repetitions; removing the calls `GET /api/practice`, `GET /api/practice/mistakes` and the field `practice` of `POST /api/tests`. The API check refuses a removal; the page just stops using them.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Engine of a lesson | practice by steps with a mark that it is a lesson | the steps are the drills and then real words the proposal asks for; no second set of rules | a new kind of text with own limits |
| A mix | the same engine with every item of the part, begun at the step `mixed` | each item gets a line, a bad line leads back as always | the random text of full practice: it has no end but a time |
| Words of a mix | the list given to the line writer is that of the group; when no word of it holds the item, the whole list | "words of a row" stay what they were | words of any kind in a mix of a row |
| Lessons of words | 6 random words of the length, as a mix of them | random long words stay trainable; the word list has no order of frequency to pick fixed ones by | a lesson for each of 5000 words |
| End of a lesson | the answer to the call for the next line says `done` when every item passed; the page then ends the test at the time of its last key | the counting stays in the program; no new call | the page counts shares |
| Time | the length of a lesson is 3600 seconds, a length only a lesson can have; the page shows the time that has passed | one clock and one result count for all; a page left open ends some day | no length at all: every sum over a test would need a second way |
| What is passed | kept in the history, from every finished practice by steps that is no mix: an item that passed is passed for good, otherwise the last step reached; a mix by its part, when all its items passed | follows from the journal, also from practice typed in 0.8 and later; nothing new is stored | an own file of progress |
| To repeat | passed and weak by mistakes now, by `WeakSpotPolicy` | one rule for "weak" | an own rule |
| Capital letters | each word of the lines at `words` and `mixed` is capitalized with the chance full practice uses | Full practice had the switch; nothing is lost | no capitals |
| Several lessons | the items named in one start, as the report names several today | no new rule | one text that mixes them without steps |
| One item from the report or the keyboard | a lesson of it, also for a word | the same item is always trained the same way | practice of 5 minutes for one item |
| "Practise weak spots" | stays practice of 5 minutes of several mistakes, under Repeat | it is repeating | a lesson |
| Order in a part | rows of letters from the strong fingers outwards: `fjdksalgh`, `rueiwotyqp`, `vmcnbxz`; combinations by frequency; digits and symbols as the catalogue has them | as typing courses do | the order of the keyboard |

### API

Only new calls and optional fields.

| Call | Content |
| --- | --- |
| `GET /api/lessons` | `courses` in the order of the menu: `what`, `passed` and `total` (numbers of lessons), `parts`, and `next`, the lesson to offer, left out without one. A part has `id` and `lessons`; a lesson has `name`, `mix` (true for a mix, then `name` is the id of its group), `state` (`new`, `begun`, `passed`, `repeat`) and, for `begun`, `step` |
| `POST /api/lessons` | in: `what`, exactly one of `items` (names, each once) and `mix` (the id of a group), optional `capitals`; out: `id`, `seconds`, `spots`, `lines` as `POST /api/mistake-practice` gives, and `lesson` (`capitals`, and `mix` for a mix). An item no word holds, or an unknown group, is refused as practice refuses it |
| `POST /api/tests/{id}/lines` | out: an optional `done`, true when the lesson is over; then no line is added to the journal and `line` is the last one the page has |
| `POST /api/tests/{id}/keys` | `steps` of the start takes an optional `lesson` as above; only with it `seconds` may be 3600 |

Ids of the groups are those of `GET /api/practice`. Parts of letters: `home-row`, `top-row`, `bottom-row`, each with its mix last, and `together` with the mixes `left-hand`, `right-hand`, `all`. Combinations: `2` to `5`, each with its mix. Words: one part with the mixes `short`, `medium`, `long`. Numbers: one part with the digits and the mixes `left-hand`, `right-hand`, `all`. Symbols: `punctuation`, `brackets`, `signs`, each with its mix, and `together` with `all`. That makes 32, 52, 3, 13 and 36 lessons with the built-in list.

The journal: `steps` of `test_started` gets an optional `lesson` with `capitals` and, for a mix, `mix`; `what` of a mix is the kind of its spots. A journal line without it reads as before.

### Older version

The released 0.10.0 was run on a made-up journal with one normal test and one passed lesson of "b" with 9 added lines:

| What | 0.10.0 |
| --- | --- |
| The start with `lesson` | skipped; a warning at every start and `stats` counts it ("1 lines of the journal cannot be read and are skipped") |
| The added lines, the keys and the end of the lesson | read and left out without a warning: they belong to no test it knows; practice statistics lack the lesson, its results answer 404 |
| Normal tests | counted as before |
| The file | stays byte for byte; new tests are added after it |
| 0.11.0 started again afterwards | sees the lesson, its results, that "b" is passed, and the test typed in 0.10.0 |

### Core

- `ladder`: the start takes the mark of a lesson; the course begins at `mixed` for a mix and says when all have passed; the line writer takes the list of words and the wish for capitals.
- A folder `lesson`: the courses built from the catalogue of `practice`; the progress of lessons, fed by the history when a test ends; the state, the count and the next lesson.
- The use cases: show the courses, start a lesson; the next line answers `done`.

### Page

- The feature `practice` becomes two: `courses` and `repeat`. What only full practice used is deleted, with its tests.
- The menu has four places. The open place follows from what is typed: a lesson is under Courses, other practice by steps under Repeat. The course, the switch for capitals and the kind in Repeat are kept while the page is open; the picked lessons go when they are started.
- The typing session gets a third wish beside a test and practice by steps: a lesson. Tab gives the same lesson anew.
- The results of a lesson ask for the courses again and offer `next` of the same course. They keep the way to the review.
- No new styles where one in use will do. What the former Practice page alone used makes room.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `lessons` | Places | Vitest, Playwright |
| `lessons` | Place of a lesson | Vitest |
| `lessons` | Course of letters | unit, slice, Vitest |
| `lessons` | Course of combinations | unit, slice |
| `lessons` | Passed lessons of a course | unit, slice, Vitest |
| `lessons` | Letter in no word | unit, slice |
| `lessons` | No long words | unit, slice |
| `lessons` | Lesson of a letter | unit, slice |
| `lessons` | Line typed well in a lesson | slice |
| `lessons` | Last step passed | unit, slice, Vitest, Playwright |
| `lessons` | Stopped lesson | slice, Vitest |
| `lessons` | Mix of the home row | unit, slice |
| `lessons` | Mix passed | unit, slice |
| `lessons` | Long words | unit, slice |
| `lessons` | Two letters together | slice, Vitest |
| `lessons` | One of two passed | unit, slice |
| `lessons` | Passed after a restart | component, real folder |
| `lessons` | Passed in Repeat | unit, slice |
| `lessons` | Passed lesson typed again badly | unit, slice |
| `lessons` | Begun lesson | unit, slice, Vitest |
| `lessons` | Passed lesson goes wrong again | unit, slice, Vitest |
| `lessons` | Continue | unit, slice, Vitest |
| `lessons` | Any lesson is open | slice, Vitest |
| `lessons` | All passed | unit, slice |
| `lessons` | Capitals on | unit, slice |
| `lessons` | No capitals in keys | unit |
| `lessons` | No switch for numbers | Vitest |
| `lessons` | Time of a lesson | Vitest |
| `lessons` | No length | Vitest |
| `lessons` | Next lesson from the results | Vitest |
| `lessons` | Again | Vitest |
| `lessons` | Back to the courses | Vitest, Playwright |
| `practice` | One spot of the report | slice, Vitest |
| `practice` | Back to the choice | Vitest |
| `practice` | Two modes | Vitest, Playwright |
| `keyboard-map` | Practice from the keyboard | Vitest, Playwright |
| `key-journal` | Recorded lesson | slice, component |
| `mistake-practice` | No samples yet | slice, Vitest |

The other scenarios of the changed requirements keep their tests; only the names Repeat and lesson change in them:

| Capability | Scenario | Level |
| --- | --- | --- |
| `practice` | Group without words | slice |
| `practice` | Capitals on | unit, slice |
| `practice` | Small letter for a capital one | Vitest |
| `practice` | No capitals for numbers and symbols | slice |
| `practice` | New practice text | Playwright |
| `practice` | Practice leaves tests alone | unit, slice |
| `practice` | Mistakes of a group | slice |
| `practice` | The next text follows new mistakes | slice, Vitest |
| `practice` | All listed spots | slice, Vitest |
| `practice` | Steps from the report | slice |
| `mistake-practice` | All kinds | unit, slice, Vitest |
| `mistake-practice` | One kind | slice, Vitest |
| `mistake-practice` | Overlapping combinations | unit, slice |
| `mistake-practice` | No mistakes now | slice, Vitest |
| `mistake-practice` | Passed and stopped | unit, slice, Vitest |
| `mistake-practice` | Mistake without a finished line | unit, slice |
| `mistake-practice` | Practise again | slice, Vitest |
| `key-journal` | Recorded lines | slice, component |
| `key-journal` | Counted after a restart | component, real folder |
| `key-journal` | No normal test | slice |
| `keyboard-map` | Same share as the weak spot | unit, slice |
| `keyboard-map` | Keyboard of this test | unit, slice, Vitest |
| `key-journal` | Recorded practice | component, real folder |
| `key-journal` | Journal of an older version | component, real folder |
| `key-journal` | Recorded practice by mistakes | component, real folder |
| `key-journal` | Trainer started again before practice is typed | component, real folder |
| `mistake-practice` | Turns | unit, slice |
| `mistake-practice` | Passed mistake | unit, slice |
| `mistake-practice` | All passed before the end | unit, slice |
| `typing-test` | Right and wrong letters | Vitest |
| `typing-test` | Corrected letter | Vitest |
| `typing-test` | Time left in a long test | Vitest |

## Interface mock

Made by the unattended run: the user picked the scheme from drawn options ("Учить, повторять, проверять") and then asked to go on without questions. The clickable page is `mock/index.tsx`.

| Screen | Light | Dark |
| --- | --- | --- |
| Courses, letters | [light](mock/letters-light.png) | [dark](mock/letters-dark.png) |
| Courses, combinations | [light](mock/combinations-light.png) | [dark](mock/combinations-dark.png) |
| Several lessons picked | [light](mock/several-light.png) | [dark](mock/several-dark.png) |
| A lesson while typing | [light](mock/lesson-typing-light.png) | [dark](mock/lesson-typing-dark.png) |
| Results of a lesson | [light](mock/lesson-results-light.png) | [dark](mock/lesson-results-dark.png) |
| Repeat | [light](mock/repeat-light.png) | [dark](mock/repeat-dark.png) |

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Places | Test, Courses, Repeat, Statistics | courses beside Practice; one button that decides all | the user's pick |
| Name of the repeating place | Repeat | Review | the review of a test has that name |
| Several lessons | a switch "Pick several"; without it a click starts a lesson | a tick on every lesson | one click is the common case |

These pictures replace the older ones of the Practice page (`letters`, `symbols`, `mistakes`): the page is gone by the user's pick.

## Risks / Trade-offs

- [The calls of full practice have no page any more] → they stay tested and documented; a later major version may drop them.
- [Practice of a chosen length for one group is gone] → a mix trains the same group and ends when it is passed; the user saw this loss before picking the scheme.
- [A mix of all symbols has 32 lines] → the user can stop at any time; the parts have mixes of their own.
- [The style limit] → the new screens use styles in use.
