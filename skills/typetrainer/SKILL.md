---
name: typetrainer
description: >-
  Open the local touch-typing trainer and answer questions about typing progress from its statistics. Use when the
  user says "open the trainer", "start typetrainer", "I want to practise typing", or asks "how is my typing going",
  "did I get faster this month", "which letters are my weak ones", "what should I practise".
---

# typetrainer

A touch-typing trainer that runs on the user's own computer: one program serves the page and prints the statistics.
Nothing is sent anywhere, so keep it that way: the statistics stay in the conversation.

## Find the program

1. `command -v typetrainer`: when it prints a path, use `typetrainer`.
2. Else look for a clone of the typetrainer repository and use `app/app/target/release/typetrainer` in it. When that
   file is missing, run `just build` in the clone first; its `README.md` names the tools this needs.
3. Neither is there: tell the user and ask where the program is.

## Open the trainer

1. Start `typetrainer serve` in the background; it runs until it is stopped. Keep its output.
2. Within a second or two it prints a line with the link of the page:
   - `✓ typetrainer <version> is running: http://127.0.0.1:<port>` for a new start;
   - `● already running: http://127.0.0.1:<port>` when a trainer runs already; that start ends at once with success.
3. Open the printed link in the browser and tell it to the user. Never guess the port: the settings can change it.

A start that fails prints the reason and what to do on the error output and ends with code 1. Show the user that reason.
To stop a trainer you started, end that background command. Never stop a trainer you did not start.

## Answer a question about progress

`typetrainer stats` prints one line of JSON. It needs no running trainer and changes no file. Never read or change the
journal file yourself: counting its keys in another way gives other numbers than the page.

| Question | Command |
| --- | --- |
| How is it going? This month? | `typetrainer stats` |
| Today, this week, this year, since the beginning | `typetrainer stats --period day`, `week`, `year` or `all` |
| How does practice go? | `typetrainer stats --of practice` |
| How does one letter go? | `typetrainer stats --what letters --name r` |
| How does one combination or word go? | `typetrainer stats --what combinations --name th`, `--what words --name their` |
| Every row, not only the worst 20 of each table | `typetrainer stats --rows 0` |

The options combine, such as `--period year --what letters --name r`. A period ends today: a week is the last 7 days, a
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
- Tests and practice are never mixed. Practice is harder, so a lower speed there is no step back.

Answer in rounded numbers: how many tests, the speed and the accuracy now, and the change since the period before.
Say "the last 30 days", not "this month". With fewer than 5 tests say that it is too early to judge.

## Say what to practise

1. From `letters`, `combinations` and `words` take the rows under 95 % right. They come worst first; keep that order.
2. Rows that are pieces of one word (`roba`, `obabl`, "probably") are one weak spot: name the word, or the
   shortest piece when several words hold it. Then name up to 3 weak spots of each table.
3. Name a letter that is right but far slower than the others, such as 34 against about 55 words per minute, as slow.
   The worst rows are sorted by accuracy, so look for slow ones with `--rows 0`.
4. Say where to train it. Practice is started by the user on the page: **Practice** in the menu, then
   - the worst mistakes: **My mistakes**, **All** or one kind such as **Combinations**, **Start**. The trainer picks them
     and leads each from single keys to words; the page shows which ones before the start;
   - letters of your list that are not among them: **Full practice**, **Letters**, a click on each letter, **Start**.
5. **My mistakes** counts tests and practice together over all time, or only the last 3 days a spot was typed when these
   went worse, so its list and percents differ from `stats`. Say so when you send the user there.

Offer to open the trainer when it is not open yet.
