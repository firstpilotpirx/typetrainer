## Context

The history keeps the result of every finished test and sums per spot over all tests, without dates. The journal holds every key with the start time of its test. The page has Test and Practice and one line chart in the results.

## Goals / Non-Goals

**Goals:** statistics of a period from one set of rules for the page and the command; the agreed page; the agent skill.

**Non-Goals:** digits and symbols in the tables; a stored summary; practice started from the tables.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Where counting lives | the typing component's core, in a folder `statistics` of its domain, on top of the results and the samples of `weakspot` | same keys, same rules | the page or the command counting on their own |
| Source | the journal is read for each question | right for every old test; the command and the server give the same numbers; nothing new to store | sums per day and spot in memory: about 2 million entries after some years |
| Speed on a long journal | the whole journal is read each time. Measured in task 2.4 on an invented journal of 2000 tests of a minute (250 letters each, 1 million lines, 170 MB) in a release build, 5 questions each: all time 1.3 s, a month 0.9 s, one combination over all time 1.2 s. That is under the 2 seconds set as the limit, so the lines of key releases, half of all lines, are not skipped before parsing. Should a journal grow past that, they can be, only for statistics: no rule counts a release, but the start of the server needs them to refuse keys sent twice | a promise only where a measurement shows the need | a summary file: a second truth |
| Week, month, year | the last 7 and 30 days with today; this calendar month and the 11 before | on the 1st of a month the page is not empty; the mock shows a year of 12 months | calendar week, month and year |
| Period before | the same number of days, or 12 months, right before; for the day yesterday; none for all time | what "since last month" means to the user | the same days a year ago |
| Weight of a test | its counted time | 5 minutes say more than 30 seconds; one rule for the three numbers | each test equal |
| Slots of all time | days, weeks from Monday, calendar months, quarters or years, the shortest with at most 15 from the first to the last test, empty ones too; years when even they are more | the axis stays readable for a new and an old user | always months |
| Speed of a spot | 12 000 divided by its average milliseconds per letter, the time as in `weak-spots` | words per minute are what the user asked for; 300 ms are 40 | milliseconds, as in the report |
| Consistency of a spot | 100 % less the standard deviation of its counted times as a share of their mean, not under 0; the times are those of single letters, for a combination or a word those of its letters after the first; none with fewer than 2 times | the rule of a test on the times of a spot | none for a spot: the third number would be empty |
| Smallest samples | those of `weak-spots` in the period for a row of a table; a point of the progress of a spot needs 1 sample | one slip in one word is not 0 % | every spot listed |
| Today | the computer's local date, behind a port | tests can set it | the date the page sends: the command has none |
| Shape of the answer | one record for the calls and the command, both from the same settings and word list | they cannot differ; a server started before an edit of the word list keeps the old one until it is started again | a text for the command |
| Reading without a trace | the command reads the journal without making or closing files; a missing one is an empty history | an agent's question changes nothing | the way of the server, which makes the folder |

### API

Only new calls (R-171). They take their choice from the address, so `axum` gets its feature `query`.

| Call | Answer |
| --- | --- |
| `GET /api/statistics?period=&of=` | `tests` (how many), optional `now` and `before`, `points`, `letters`, `combinations`, `words`, each with `count` (how many there are) and `rows` |
| `GET /api/statistics/spot?period=&of=&what=&name=` | optional `now` and `before`, `points` |

- `period`: `day`, `week`, `month`, `year`, `all`; `of`: `tests`, `practice`; `what`: `letters`, `combinations`, `words`. A wrong value answers 400, a journal that cannot be read 500.
- `now`, `before` and every point hold `speed`, `accuracy` and `consistency` as in the results of a test; for a spot `speed` and `consistency` are optional. A point also has `from`: the start time of the test for the day, else the first date of its slot, and `slot`: `test`, `day`, `two_days`, `week`, `month`, `quarter` or `year`.
- A row has `name`, `right` (percent, as `accuracy`), and optional `speed`.

### Command

`typetrainer stats [--period month] [--of tests] [--what letters --name r] [--rows 20] [--config FILE]` prints the answer of the matching call as JSON. `--rows` limits the rows of each table, `0` means all; `count` still tells how many there are; `--what` and `--name` go together. The settings are found as for `serve`. Wrong options end with code 2, a journal, word list or settings that cannot be read with code 1 and a line on the error output.

### Page

- A feature `statistics`; the line chart of the results moves to the shared parts and is used by both. No library is added: the table is the page's own, with sorting in the model.
- The size limits of the page stay (3.6 kB of script and 0.2 kB of style are free), so new parts reuse the classes in use, and code used once by older screens is shared before new code is added. The limits are not raised.
- The choice of period, kind and number is kept while the page is open; it starts with month, tests and speed. An answer that comes after a newer question is dropped.
- A running test is left as when Practice is opened; going back to Test shows a new text.
- Tables show 8 rows, after "Show all" up to 200, which the button then names: "Show 200 of 4100"; sorting covers all rows. Red and the differences follow the rounded numbers on the screen: under 90 is red.

| Where | Text |
| --- | --- |
| No tests in the period | "No tests in this period." / "No practice in this period.", also while a spot is picked |
| Table without rows | "Too few samples yet." |
| Spot not typed in the period | "Nothing about th in this period." |
| Not loaded | "The statistics could not be loaded." |
| Difference | "+4 since last month"; the day "since yesterday"; all time "since the first test"; without a period before nothing |

### Agent skill

`skills/typetrainer/SKILL.md`: when to use it, how to find the program, how to start it in the background and open the link it prints (`serve` prints the link of a trainer that already runs), which command answers which question, how to read the numbers, and that the journal is never read. `README.md` tells how to give it to an agent.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `progress-statistics` | Opened without a test before | Vitest, Playwright |
| `progress-statistics` | A new test counts at once | slice, Playwright |
| `progress-statistics` | No tests in the period | slice, Vitest |
| `progress-statistics` | Statistics cannot be loaded | slice, Vitest |
| `progress-statistics` | Last 7 days | unit, slice |
| `progress-statistics` | Test before midnight | unit, slice |
| `progress-statistics` | Practice does not lower the tests | slice |
| `progress-statistics` | Practice alone | slice, Vitest |
| `progress-statistics` | Long and short test | unit, slice |
| `progress-statistics` | Better than before | unit, slice, Vitest |
| `progress-statistics` | Nothing before | slice, Vitest |
| `progress-statistics` | Another number is chosen | Vitest |
| `progress-statistics` | Day without a test | unit, slice |
| `progress-statistics` | All time of a new user | unit, slice |
| `progress-statistics` | Known accuracy and speed | unit, slice |
| `progress-statistics` | Too few samples in the period | slice |
| `progress-statistics` | Nothing with enough samples | slice, Vitest |
| `progress-statistics` | Sorted by speed | Vitest |
| `progress-statistics` | Combinations of three letters | Vitest |
| `progress-statistics` | More rows than fit | Vitest |
| `progress-statistics` | One combination | slice, Vitest, Playwright |
| `progress-statistics` | Back to the whole typing | Vitest |
| `progress-statistics` | Spot not typed in another period | slice, Vitest |
| `agent-access` | Statistics without the server | E2E |
| `agent-access` | Same numbers as the page | E2E |
| `agent-access` | No journal yet | E2E |
| `agent-access` | Wrong wish | E2E |
| `agent-access` | Something cannot be read | E2E |
| `agent-access` | Open the trainer | a trial with an agent before the archive |
| `agent-access` | Question about progress | a trial with an agent before the archive |

### Trial with an agent

A fresh agent with only the skill, an invented journal of 200 days and a trainer that was not running:

| Said | What it did | Fixed in the skill |
| --- | --- | --- |
| "open the trainer" | started `serve`, read the link and opened the page | how to stop it |
| "how did my typing go this month, and what should I practise?" | ran `stats` and answered with its numbers, their change and the weak letters | combinations are trained by My mistakes, not by a click; pieces of one word are one spot; words and slow letters are named; why My mistakes shows other percents |

## Interface mock

Agreed with the user: the page [dark](mock/statistics-dark.png), [light](mock/statistics-light.png); one combination picked [dark](mock/picked-dark.png), [light](mock/picked-light.png).

| What | Chosen | Why |
| --- | --- | --- |
| Choice of the number | a click on the number itself | the three numbers stand there anyway |
| Tables | three side by side, the worst first | the weak ones are seen at once |
| Progress of a spot | in the same chart after a click on its name | no second chart |
| Tests / Practice | a switch, never together | practice is harder |

The mock sorts only the rows it shows and keeps the consistency and the differences when a spot is picked; the program follows the specs.

## Risks / Trade-offs

- [A new period is read from the whole journal] → measured in task 2.4; read outside the threads that answer calls and without holding the history.
- [Few tests in a slot make the line jump] → the numbers above the chart are for the whole period.
- [The first change drew a Progress screen] → these pictures replace `progress-dark.png` and `progress-light.png` of `add-trainer-foundation`, which were never built.
- [The menu gets a third place, so older pictures of whole screens differ] → the agreed pictures are compared without the menu, or a new picture needs the user's yes.
