---
name: typetrainer
description: >-
  Open the local touch-typing trainer and answer questions about typing progress from its statistics. Use when the
  user says "open the trainer", "start typetrainer", "I want to practise typing", or asks "how is my typing going",
  "did I get faster this month", "which letters are my weak ones", "are my weak letters getting better", "do I correct
  my mistakes", "what should I practise".
---

# typetrainer

A touch-typing trainer that runs on the user's own computer: one program serves the page and prints the statistics.
Nothing is sent anywhere, so keep it that way: the statistics stay in the conversation.

## Find the program

1. `command -v typetrainer`: when it prints a path, use `typetrainer`.
2. Else `~/.local/share/typetrainer/service/typetrainer`: it is there while the trainer runs all the time.
3. Else look for a clone of the typetrainer repository and use `app/app/target/release/typetrainer` in it. When that
   file is missing, run `just build` in the clone first; its `README.md` names the tools this needs.
4. None is there: tell the user and ask where the program is.

## Open the trainer

1. Run `typetrainer service status`. When it prints `✓ typetrainer <version> always runs: http://127.0.0.1:<port>`, the
   trainer runs all the time: go to step 4 with that link and start nothing. When it ends with an error, show the user
   its text.
2. When it prints `● the trainer does not run by itself`, or the program does not know `service`, start
   `typetrainer serve` in the background; it runs until it is stopped. Keep its output.
3. Within a second or two it prints a line with the link of the page:
   - `✓ typetrainer <version> is running: http://127.0.0.1:<port>` for a new start;
   - `● already running: http://127.0.0.1:<port>` when a trainer runs already; that start ends at once with success.
4. Open the printed link in the browser and tell it to the user. Never guess the port: the settings can change it.

`typetrainer service on` and `service off` turn the permanent run on and off, on macOS only. Run them only when the user
asks for it. After a change of the settings `service on` starts it with the new ones.

A start that fails prints the reason and what to do on the error output and ends with code 1. Show the user that reason.
To stop a trainer you started, end that background command. Never stop a trainer you did not start.

## Answer a question about progress

`typetrainer stats` prints one line of JSON. It needs no running trainer and changes no file. Never read or change the
journal file yourself: counting its keys in another way gives other numbers than the page.

| Question | Command |
| --- | --- |
| How is it going? This month? | `typetrainer stats` |
| Today, this week, this year, since the beginning | `typetrainer stats --period day`, `week`, `year` or `all` |
| How does practice, every lesson and Repeat together, go? | `typetrainer stats --of practice` |
| How does one letter go? | `typetrainer stats --what letters --name r` |
| How does one combination or word go? | `typetrainer stats --what combinations --name th`, `--what words --name their` |
| Do the weak letters, combinations and words get learned? Which were learned, which are new? | `typetrainer stats --view weak` |
| How many mistakes, how many corrected, how long did it take? How did single tests go? | `typetrainer stats --view tests` |
| The same for practice | `typetrainer stats --view tests --of practice` |
| Every row, not only the first 20 of each table | `typetrainer stats --rows 0` |

The options combine, such as `--period year --what letters --name r`. `--view weak` takes no `--of`, and `--what` with
`--name` go only with the view `typing`, the one without `--view`. A period ends today: a week is the last 7 days, a
month the last 30, a year this month and the 11 before it. When the trainer was started with `--config <file>`, give
`stats` the same option.

## Read the numbers

| Field | Meaning |
| --- | --- |
| `tests` | how many finished tests, or practices, were counted; not in the answer about one letter, combination or word |
| `now` | the averages of the period; missing: nothing was typed in it |
| `before` | the same for the period of the same length right before; missing: nothing was typed then. `--period all` never has it: compare the first and the last of `points` |
| `points` | the progress, the oldest first. `from` is the first date of a slot, or the start time of a test; `slot` is what one point covers: `test`, `day`, `two_days`, `week`, `month`, `quarter` or `year`. A slot without typing has no point |
| `letters`, `combinations`, `words` | `count` is how many there are, `rows` the worst of them first; not in the answer about one letter, combination or word |

- `speed` is in words of 5 letters per minute, higher is better. `accuracy` and, in a row, `right` are percent of right
  ones; a corrected mistake still counts as a mistake. `consistency` is percent, 100 for a perfectly even speed.
- `speed` or `consistency` can be missing for a letter, combination or word: too few times were measured.
- A row needs enough samples in the period: 10 for a letter, 5 for a combination, 2 for a word. What is not listed was
  typed too seldom to judge, not typed well. With empty tables, ask for a longer period.
- Tests and practice are never mixed, except in `--view weak`, which counts both together: practice is where weak spots
  are learned. Practice is harder, so a lower speed there is no step back.

Answer in rounded numbers: how many tests, the speed and the accuracy now, and the change since the period before.
Say "the last 30 days", not "this month". With fewer than 5 tests say that it is too early to judge.

### `--view weak`: are the weak ones getting learned

`letters`, `combinations` and `words` each have:

| Field | Meaning |
| --- | --- |
| `weak` | how many are weak by mistakes at the end of the period |
| `learned` | how many were weak in the period and are not at its end |
| `new` | how many are weak at the end and were not when the period began; always 0 when nothing was typed before it, as for `--period all` |
| `judged` | `false`: too little was typed to judge any of them, so `weak` 0 is no praise |
| `points` | how many were weak at the end of each slot, the oldest first; fewer is better |
| `count`, `rows` | every one that was weak at some time in the period: the weak ones first, the smallest `now` first, then the learned ones |

In a row `then` is the percent of right ones when the period began, or when it became weak in it; `now` is that of the
last 3 days it was typed, or the same as `then` when it was not typed since. `state` sums it up: `learned`, `better`,
`worse`, `same` or `new`; one that is `better` is still weak. A spot weak only by slowness is not here. Tell `weak`,
`learned` and `new` first, then a few rows by name. Combinations overlap, so one slip can make several of them weak:
compare the counts, do not add them up.

### `--view tests`: mistakes and corrections

| Field | Meaning |
| --- | --- |
| `count` | how many tests, or practices, the period has |
| `corrections` | over all of them: `mistakes`, how many were `corrected`, how many are `left` wrong, `erased` letters, the `seconds` corrections took and their `share` of the typing in percent |
| `rows` | the tests, the newest first: `started_at`, how many `seconds` it lasted, `speed`, `accuracy`, `mistakes` and `left`; `test` is its id |

Several wrong letters in a row are one mistake here. To see what was typed in a test, letter by letter, send the user to
the page: **Statistics**, **History**, a click on the test.

## Say what to practise

1. From `letters`, `combinations` and `words` take the rows under 95 % right. They come worst first; keep that order.
2. Rows that are pieces of one word (`roba`, `obabl`, "probably") are one weak spot: name the word, or the
   shortest piece when several words hold it. Then name up to 3 weak spots of each table.
3. Name a letter that is right but far slower than the others, such as 34 against about 55 words per minute, as slow.
   The worst rows are sorted by accuracy, so look for slow ones with `--rows 0`.
4. Say where to train it. The user starts it on the page:
   - the worst mistakes: **Repeat** in the menu, **All** or one kind such as **Combinations**, **Start**. The trainer
     picks them and leads each from single keys to words; the page shows which ones before the start;
   - one letter, frequent combination, digit or symbol: **Courses** in the menu, its course, a click on its lesson. A
     few together: **Pick several**, a click on each, **Start**. A lesson ends when its last step is passed.
5. **Repeat** counts tests and practice together over all time, or only the last 3 days a spot was typed when these
   went worse, so its list and percents differ from `stats`. Say so when you send the user there.

Offer to open the trainer when it is not open yet.
