## Context

The journal holds every press and release with its expected letter, its time and its place, Backspace included, since the first version. The statistics read it anew for each question. Weak spots are judged over all tests, with the last 3 days a spot was typed; nothing keeps how they stood on an earlier day.

## Goals / Non-Goals

**Goals:** the review, the numbers of correction and the progress of the weak spots, each from one set of rules for the page and the command; the agreed page.

**Non-Goals:** a new line in the journal; stored summaries; a replay in real time; the review of one test by command.

## Decisions

| Question | Chosen | Why | Rejected |
| --- | --- | --- | --- |
| Where counting lives | the typing component's core: domain folders `review` and `weakprogress` beside `statistics` and `weakspot` | same rules as today; no folder grows over its limit | counting on the page |
| Source | the journal, read for each question | tests typed before this version count; nothing to keep in step | sums per day in a file: a second truth |
| What a mistake is | a wrong letter that does not follow another wrong one, as in `weak-spots` and its type for typed places | the numbers fit those of the report | every wrong press |
| Letters of a mistake | the needed and the typed letters of the whole row of wrong ones, up to the end of the word it began in | a skipped letter is seen at once | the first letter only |
| Whose erased letters | of one run of Backspace, each erased place belongs to the last mistake at or before it that the run reaches and that is not corrected yet; else to no mistake, but to the sum of the test | right letters typed after a slip are its cost too | all to the newest mistake |
| Time of corrections | the pauses between presses while a later corrected mistake is open, each at most once; pauses over 2 seconds left out | two open mistakes do not count twice; the rule for pauses is that of the weak spots | from the first Backspace: what was typed on top is lost too |
| State of a weak spot on a day | the rule of `weak-spots` applied after the last finished test of that day, over everything typed until then | the same list as My mistakes had that day | the share of the period only: too few samples |
| Shown spots | weak at the end of the day before the period, or at the end of a day in it | what came and went within a day is noise | after each test |
| New | weak at the end, not weak before the period, and something was typed before the period | a new user would see only "new"; all time has no before | every spot that became weak |
| Then and now | then: the share that made it weak, at the start of the period or on the day it became weak; now: the last 3 days typed with enough samples, else all; not typed since then: the same share as then | now must move soon after practice | averages of two periods |
| Tests and practice | together in the view of the weak spots only. This replaces, for that view, "Progress uses normal tests only" of `docs/product/requirements.md` and "a switch, never together" of `add-progress-and-agent-access`; the user agreed to it with the mock | weak spots are judged over both, and practice is where they are learned | the switch of the other views |
| Points of the day | the state after each test or practice, since a day has no other points; the table still follows the end of the day | a line of one point says nothing | no line for the day |
| Slow spots | left out | slowness is relative to the average, so a spot can turn slow without a change of its own | a second list |
| Reading time | the same reading of the whole journal as all time; the calls run beside the threads that answer. Measured in task 3.4 on an invented journal of 2000 tests of a minute over two years (250 letters each, 1.05 million lines, 173 MB) in a release build, 5 questions each, while other work loaded the machine: first the weak spots took 2.4–3.3 s for all time and the list of tests 1.7–2.3 s, over the limit of 2 seconds. So the statistics and the review now pass over the lines of key releases, half of all, before parsing: no rule counts a release. After that, in the same conditions: weak spots of all time 1.1 s, of a month 1.0 s, one letter 0.9 s, the list of tests 0.7 s, one review 0.6 s, and the older statistics of all time 1.1 s instead of 2.3 s | a promise only where a measurement shows the need | caching |

### API

Only new calls.

| Call | Answer |
| --- | --- |
| `GET /api/statistics/weak?period=` | `letters`, `combinations`, `words`; each `weak`, `learned`, `new`, `judged` (whether any had enough samples), `points` (`from`, `slot`, `weak`), `count` and `rows` (`name`, `then`, `now`, `state`), at most 200 rows |
| `GET /api/statistics/weak/spot?period=&what=&name=` | `points` (`from`, `slot`, `right`), tests and practice together |
| `GET /api/statistics/tests?period=&of=` | `count`, `corrections`, `rows` (`test`, `started_at`, `seconds`, `speed`, `accuracy`, `mistakes`, `left`), the newest 200 |
| the review of one test, beside the call for its results | `started_at`, `seconds`, `speed`, `accuracy`, `corrections`, `text` (runs of `letters` with a `mark`: `right`, `corrected`, `wrong`), `mistakes` (`word`, `at`, `needed`, `typed`, `erased`, `corrected`); 404 for an unknown or unfinished test |

- `corrections`: `mistakes`, `corrected`, `left`, `erased`, `seconds` and `share` (percent of the counted time).
- `state`: `learned`, `better`, `worse`, `same`, `new`. `then` and `now` are percents; the state follows them rounded to whole percents, in the core.
- Enter is shown as the sign the typing screen uses. A wrong value answers 400, a journal that cannot be read 500.

### Command

`typetrainer stats --view typing|weak|tests` prints the answer of the matching call; `typing` is the default and prints what it prints today. `--rows` limits the rows of each table; 0 prints all, also over the 200 of the calls. `--view weak` takes no `--of`, and `--what` with `--name` go only with `typing`: otherwise the command ends with code 2 and says why.

### Page

- The feature `statistics` gets the views; a new feature `review` holds the screen of one test, used by the history and by the results; `app/` joins the three, no feature imports another. The chart, the switch rows, the table head with sorting and the number tiles are shared with what exists.
- The results get a plain button "What you typed"; the review then has "← Results" instead of "← All tests". The review opens at its top; the results stay as they were after going back.
- Sorting covers the rows the page got, at most 200.
- The view starts with Typing and, like the period, is kept while the page is open. An answer that comes after a newer question is dropped.
- Limits of the page stay: 88 kB of script (81.6 in use) and 4 kB of style (3.92 in use), so the new parts reuse the classes in use. When the style cannot fit after that, the work stops and asks; the limit is not raised on its own.

| Where | Text |
| --- | --- |
| Views | "Typing", "Weak spots", "History" |
| Nothing weak | "No letter was weak in this period." (combination, word) |
| Too little typed | "Too few samples yet." |
| Weak ones, nothing typed in the period | "Nothing typed in this period." in place of the line |
| No tests | "No tests in this period." / "No practice in this period." |
| No mistakes | "No mistakes in this test." |
| Not loaded | "The statistics could not be loaded." / "The test could not be loaded." |
| More than 200 | "The newest 200 of 250." / "The first 200 of 250." |

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `key-review` | Three kinds of places | unit, slice, Vitest |
| `key-review` | Test of an older version | component |
| `key-review` | Practice whose text grew | slice |
| `key-review` | Corrected mistake | unit, slice, Vitest |
| `key-review` | Right letters erased too | unit |
| `key-review` | Skipped letter | unit |
| `key-review` | Erased and not typed again | unit |
| `key-review` | No mistakes | slice, Vitest |
| `key-review` | Numbers of one test | unit, slice, Vitest |
| `key-review` | Right letters erased without a mistake | unit |
| `key-review` | Numbers of a period | slice |
| `key-review` | Pause during a correction | unit |
| `key-review` | Old test | slice, Playwright |
| `key-review` | Back to the list | Vitest |
| `key-review` | Unfinished test | slice |
| `key-review` | More tests than fit | slice, Vitest |
| `key-review` | From the results | Vitest, Playwright |
| `key-review` | Review cannot be loaded | slice, Vitest |
| `weak-progress` | Weak before the period | unit, slice |
| `weak-progress` | Learned before the period | unit, slice |
| `weak-progress` | Practice counts | slice |
| `weak-progress` | Counts of the month | unit, slice, Vitest |
| `weak-progress` | Weak again | unit |
| `weak-progress` | First month of a new user | unit, slice |
| `weak-progress` | Better but weak | unit, slice |
| `weak-progress` | Learned letter | unit, slice, Playwright |
| `weak-progress` | Not typed in the period | unit |
| `weak-progress` | Order | unit, slice |
| `weak-progress` | More weak spots than fit | slice, Vitest |
| `weak-progress` | Fewer from week to week | unit, slice |
| `weak-progress` | All time | unit |
| `weak-progress` | One letter | slice, Vitest |
| `weak-progress` | Back to all | Vitest |
| `weak-progress` | No weak words | slice, Vitest |
| `weak-progress` | New user | slice, Vitest |
| `progress-statistics` | Period stays | Vitest |
| `progress-statistics` | No choice of practice for the weak spots | Vitest |
| `progress-statistics` | Tests with the most mistakes | Vitest |
| `progress-statistics` | Practice does not lower the tests | slice, as before |
| `progress-statistics` | Practice alone | slice, Vitest, as before |
| `agent-access` | Progress of the weak spots | E2E |
| `agent-access` | Corrections of a period | E2E |

## Interface mock

Agreed with the user: [the mock](mock/index.tsx) with its three screens; pictures: weak spots [dark](mock/weak-dark.png), [light](mock/weak-light.png); history [dark](mock/history-dark.png), [light](mock/history-light.png); review [dark](mock/review-dark.png), [light](mock/review-light.png).

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Place | three views of Statistics | a fourth place in the menu | the period is shared |
| Name of the list of tests | History | Tests | "Tests" stands on the switch beside it already |
| Progress of the weak spots | a tile for each kind, one line, one table | three tables side by side | then, now and the state need the width |
| Colors in the review | blue for corrected, red for left wrong, both underlined | color alone | readable without color |

The user accepted the first version. The mock draws the view Typing only as a note: it is the page of today under the row of views. The pictures of the typing view and of the results, which get only the new row and the new button, are drawn from their older mocks with that one part added and replace the older ones in the design tests.

## Risks / Trade-offs

- [Combinations overlap, so one slip can make several of them weak] → the counts tell the direction, not a number of slips; My mistakes still trains only one of them.
- [The journal is read whole for every view] → measured in task 3.4, about 1 second for 2000 tests.
- [A longer word list changes which combinations and words count, also for the past] → as in the statistics of today.
