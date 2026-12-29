# Design

## Context

The repository has no code. See proposal.md for the motivation. Constraints: the repository is public; checks run only on the developer's machine; the program must work offline as one binary.

## Interface mock

[The agreed trainer mock](mock/trainer.tsx): the test and the results are built here, the other screens by their own changes. Pictures: [test, dark](mock/typing-dark.png), [test, light](mock/typing-light.png), [results, dark](mock/report-dark.png), [results, light](mock/report-light.png). Command output: [console](mock/console.tsx).

In this change the menu holds only Test, and the result screen holds the three figures, the speed chart and "New test". Practice, Progress, "Weak spots", "Mixed up" and "Practise weak spots" are left out until they work. The "does not answer" message is a banner above the text and hides nothing the user typed.

## Goals / Non-Goals

**Goals:**
- One binary with the page inside; one set of counting rules, in Rust.
- A journal later changes can read without a migration.

**Non-Goals:**
- Any stored statistics.
- A public library API of the crates.

## Decisions

| Question | Chosen | Why | Rejected |
| --- | --- | --- | --- |
| Crates | `components/typing` (tests, words, journal, results), `components/launcher` (start command, settings, reuse of a running trainer, page and host check), `apps/typetrainer` (wiring only) | two contexts that change for different reasons; `app` joins them, so neither imports the other | one component: mixes settings with counting rules |
| Who picks words and counts | the program; the page shows the text and sends keys | counting rules in one place for the page and for agents | counting in the page |
| How keys reach the program | the page collects key events and sends a batch about once a second, at the end, and with `keepalive` when the page is hidden or closed | at most a second is at risk on a crash; no request per key | WebSocket: more parts for the same result |
| Lost or repeated batches | each key event has a number `seq` within its test; the program ignores a number it already has; the page keeps unsent events and tries again | the trainer may stop and return in the middle of a test | no retry |
| Journal | `journal.jsonl`, one JSON object per line with a `type`: `test_started`, `key`, `test_finished`; fields in § Journal lines; file mode 0600; a folder the trainer creates gets 0700, an existing one keeps its mode | append-only, readable, one line per fact | one line per test: lost when the program stops |
| Broken last line | the writer first adds a line break when the file does not end with one; the reader skips lines that do not parse and logs their count | whole lines are never changed | repairing the file: it would rewrite the journal |
| Unfinished test | a test with no `test_finished` line | nothing to write at a crash | a flag |
| State between requests | rebuilt from the journal at start (known tests, their last `seq`, recent words), then kept in memory | a restart in the middle of a test works | a database |
| Screens' language | English | the words are English and the repository is public | several languages |
| Page's components | own small components on own Tailwind tokens that follow the mock | the kit's component package is private; a public repository must build without it and must not hold its code. This departs from the kit's TypeScript matrix rule to take components from `@kit/components`: the project's rule that nothing private enters the repository ranks higher | the private package, or a copy of it |
| Built mock pages | not committed; only their sources and pictures | a built page holds the private components' code | committing the HTML |
| Word list | exactly 5000 words of SCOWL (American spelling, a to z, 2 to 12 letters and the word "a", blocked words removed): all of size 10, the commonest, then an even pick over the alphabet from size 20 to fill up; taken from the npm package `wordlist-english` 1.2.1 by a bash and jq script at development time; the result `words.txt` is committed with SCOWL's copyright text | sorted by how common words are; its licence allows copies with the notice; no download when building | lists from web search logs: unclear licence, many non-words |

### API

Described in Rust with utoipa, written to `api/openapi.yaml`, turned into Zod schemas for the page by Orval.

| Call | Body | Answer |
| --- | --- | --- |
| `GET /api/status` | — | `name`, `version` |
| `POST /api/tests` | `seconds`: 60 or 120 | `id`, `seconds`, `words` |
| `POST /api/tests/{id}/keys` | `keys`: a list of key events; until the first batch is accepted also `start`: `seconds`, `words`, `started_at` | 204 |
| `POST /api/tests/{id}/finish` | `ended`: `time` or `stopped`; `elapsed_ms` | the results |
| `GET /api/tests/{id}/results` | — | the results; 404 for an unknown or unfinished test |

- Key event: `seq`, `kind` (`press`, `release`), `at_ms` since the first letter, `expected`, `typed` (one letter, `Backspace`, or a key name of § Typing model), `word` (its index in the test), `position` (in the word; the space after a word is its last position), `correction` (the press types again a place that held a mistake).
- Results: `speed`, `accuracy`, `consistency`, `speed_by_time` (a list of `second`, `speed`, one point per 5 seconds). Finishing a finished test again answers with the same results.
- Errors: a JSON body with `message`; the status is 400, 403, 404 or 500; a call with a wrong method gets 405. The page shows the `message` of a refused call.
- A new test is written to the journal with its first key batch, so texts skipped with Tab leave no trace.
- `start` lets a trainer that was started again after the text was shown still know the test, and gives the time of the first letter even when the first batch comes late. For a test the program knows, its own words count.
- A point of `speed_by_time` is the speed of the right letter presses of the 5 seconds before it; the last one covers the rest when it is a whole second or longer.

### Journal lines

- `test_started`: `test` (unique id), `mode` (`normal`), `seconds`, `started_at` (date and time of the first letter with the time zone offset), `words`.
- `key`: `test` and the fields of a key event. The mode is that of its test, so it is written once.
- `test_finished`: `test`, `ended`, `elapsed_ms`.
- Every line has `v`, the version of the line format, 1 now.

### Typing model

- The page handles one letter per place: a wrong letter takes the place of the expected one and the cursor moves on. Backspace goes back one place, also into an earlier word.
- A test gets `seconds` × 5 words, enough for 300 words per minute.
- Every other key inside a test is recorded too, with its name in `typed`: `Dead` (a press that gave no letter), `Shift`, `Control`, `Alt`, `Meta`, and `Other` for the rest and for any key pressed together with Cmd, Ctrl or Alt. These keys do not move the cursor and are no letter presses.
- A test is recorded from its first letter to its end. The auto-repeat of a held key is no press.
- The letter received is compared, whatever the layout or Shift.

### Counting

- Presses after the test's length do not count.
- Speed: right letters in the final text, spaces included, / 5 / minutes. Minutes are the test's length, or the time typed after Escape.
- Accuracy: right letter presses / all letter presses; Backspace is no letter press.
- Consistency: 100 × (1 − standard deviation / mean) of the letter presses in each whole second, not below 0. With under 2 whole seconds it is 100 when any letter was typed.
- Rounded to whole numbers only on the screen.

### Start and access

- `typetrainer serve [--config <file>]` runs in the foreground until interrupted; `typetrainer --version` prints the version. The agent skill of a later change keeps it in the background.
- Settings: `port` (4747), `network` (false), `journal_folder`, `words_file`. Unknown keys are refused, and so is a relative path. A file named with `--config` must exist.
- The port is taken: `GET /api/status` on it; an answer with the trainer's name means a running trainer.
- `Host` must be `localhost` or an IP address, so a foreign name pointed at this computer is refused; `Origin`, when present, must equal the page's own address. This stops other sites from reading or writing.
- With `network: true` and no network the start says so and prints only the local link.
- Color is off without a terminal, with `NO_COLOR`, `--no-color` or `TERM=dumb`; `FORCE_COLOR=1` turns it on without a terminal or with `TERM=dumb`, unless `NO_COLOR` or `--no-color` is set.
- The page works from 375 px wide.
- All assets, fonts included, are inside the binary; a Content-Security-Policy allows only the page's own origin.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `typing-test` | Speed | unit, slice |
| `typing-test` | A corrected mistake counts | unit, slice |
| `typing-test` | Even speed | unit, slice |
| `word-list` | Built-in words | unit on the list, slice |
| `word-list` | Recent words are avoided | unit, slice |
| `word-list` | Too few other words | unit, slice |
| `word-list` | Own list | component, real file |
| `word-list` | Missing or empty list | component, real file |
| `key-journal` | Finished test | component, real folder |
| `key-journal` | Restart | component, real folder |
| `key-journal` | Other place | E2E |
| `key-journal` | Page closed during a test | Playwright |
| `key-journal` | Trainer stops for a moment | component, real folder |
| `key-journal` | Broken last line | component, real folder |
| `key-journal` | Journal cannot be written | component, real folder |
| `key-journal` | Keys outside a test | Playwright |
| `typing-test` | Results are the same after a restart | E2E |
| `typing-test` | Clock waits for the first letter | Playwright |
| `typing-test` | Time is over | Playwright |
| `typing-test` | Longer test | Playwright |
| `typing-test` | Right and wrong letters | Vitest, Playwright |
| `typing-test` | Corrected letter | Vitest, Playwright |
| `typing-test` | New text | Playwright |
| `typing-test` | Early finish | Playwright |
| `typing-test` | Escape before typing | Playwright |
| `trainer-server` | First start | E2E |
| `trainer-server` | No network | Playwright |
| `trainer-server` | Page opened | Playwright |
| `trainer-server` | The trainer stopped while the page is open | Playwright |
| `trainer-server` | The trainer is back | Playwright |
| `trainer-server` | Second start | E2E |
| `trainer-server` | Another program holds the port | E2E |
| `trainer-server` | Default | E2E |
| `trainer-server` | Opened to the network | E2E |
| `trainer-server` | A foreign site calls the trainer | slice, E2E |
| `trainer-server` | Interrupt | E2E |
| `trainer-settings` | No file | E2E |
| `trainer-settings` | Changed port | E2E |
| `trainer-settings` | Another file for one start | E2E |
| `trainer-settings` | Wrong value | component, real file |
| `trainer-settings` | Unknown setting | component, real file |
| `trainer-settings` | Unreadable file | component, real file |

Slice, component and E2E scenarios are Gherkin `.feature` files run by cucumber-rs, one per capability and level: `app/app/components/<component>/tests/features/{slice,component}/` and `app/e2e/tests/features/`. Unit tests are plain Rust; page tests are Vitest and Playwright.

Browser tests move the page's clock, so no test waits 60 seconds.

## Risks / Trade-offs

- [The journal grows without limit] → about 150 bytes per event, some 100 KB per minute test; reading it at start stays fast for years. A later change may add an index.
- [Two trainers on two ports write the same journal] → each line is one append write; tests have unique ids.
- [The private component package looks different after an update] → the page follows the agreed pictures, not the package.
- [`wordlist-english` is old] → used once to produce the list; the script checks count, letters and the blocked words.
