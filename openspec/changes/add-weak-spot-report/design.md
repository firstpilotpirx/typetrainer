## Context

The journal holds every key with its expected letter, place and time. The history in the core keeps the results of finished tests only and drops their keys. The Practice page offers random practice.

## Goals / Non-Goals

**Goals:** counting rules in the core, the report and My mistakes of the agreed mocks.

**Non-Goals:** progress over time and the statistics command (`add-progress-and-agent-access`); settings for the counting rules.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Where counting lives | the typing component's core, in a folder `weakspot` of its domain, beside `practice` | it reads the same keys and history | a new component: it would share all of its data |
| Unit of a sample | one place of the text, or one stretch of places for a combination or a word; wrong when any place in it holds a mistake; no sample when a place was not typed, or holds no mistake but only uncounted wrong letters | one rule for every kind; a corrected mistake counts once | share of presses: a place typed three times weighs three times |
| Which tests count | finished normal tests and practice | numbers and symbols come only in practice; a spot is learned in practice. The rule "progress uses normal tests only" stays for progress | normal tests only |
| Warm-up groups and drills | their letters count; a word counts only when the word list holds it, a combination only when a word of the list does | `rbrb` is no word and cannot be practised as one | leaving the warm-up out |
| Totals over all tests | kept in the history aggregate as sums per spot, with sums of its last 3 days typed and the counts of pairs, added when a test finishes | start already reads the whole journal; no second store | counting again on each call |
| Report of one test | the journal is read again for that test | right for every old test, without keeping its spots in memory; asked only on the switch | keeping spots of every test: about 20 KB each |
| Day of a test | the date in its start time, in the user's own zone | "3 days" are the user's days | UTC days |
| Smallest samples | letters 10, combinations, digits and symbols 5, words 2 | one minute gives 200 letters; the list has 5000 words, so one comes back rarely | 20 for all: the report stays empty for weeks |
| Weak and learned | under 95 % over all or over its last 3 days typed; learned from 98 % on those days | old good samples do not hide new mistakes; a spot leaves only when it is nearly free of mistakes, and new mistakes bring it back at once | one border over all samples |
| Slowness | 1.5 times the average time of its kind; not among My mistakes | the page is named My mistakes; slow spots are in the report and can be practised from it | one mixed score: nobody can check it |
| Numbers of the rules | constants | nobody asked to change them; a setting is a promise | settings |
| Spots in one practice | 3; chance of 3, 2 and 1 parts of 6, with fewer spots the first ones of 3, 2, 1 | "the worst most often" | equal parts |
| Mixed text | after the warm-up words come in pairs, one with a spot and one without any, in random order, turned when a word would follow itself; ordinary words come from the whole list | exactly half, also for one single word | an even chance per word: a letter as common as "e" would fill most of the text |
| Numbers by mistakes | a number with a spot has 2 to 4 digits, one of them the spot at a random place; an ordinary one has 1 to 4 digits, none of them a spot | `777` trains nothing | only spots |
| Button of the report | the listed combinations first, then letters, words, symbols, numbers | a slip is mostly in the movement between letters | a mix of kinds: the text of each kind is made in its own way |

### API

Only new calls, an optional request field and an optional answer field; nothing that exists changes (R-171).

| Call | Answer |
| --- | --- |
| `GET /api/weak-spots` | the report over all tests |
| `GET /api/tests/{id}/weak-spots` | the report of one finished test; 404 when there is none, 500 when the journal cannot be read |
| `GET /api/practice/mistakes` | for each of the five kinds its groups: `id` and a list as below |
| `POST /api/timed-tests`, and `start` of the first key batch | `practice` takes an optional `by`: `random` (default) or `mistakes`; the answer of the first call gets an optional `trained`, the spots of a practice by mistakes |

- A report holds `letters`, `combinations`, `words`, `symbols` (digits too) and `mixed_up`. The first four hold `state` (`found`, `none`, `too_few`) and `spots`; a spot has `name`, `what` (the practice kind), `group`, `right` (thousandths of a percent) and optional `delay_ms`. A pair has `expected`, `typed`, `times`. The report of one test has `found` or `none` only.
- With `by: mistakes` an empty `chosen` lets the trainer pick; a filled one names the spots. They must be of that kind and in the word list's words, need not be weak, and need not fit `group`, which only names where the choice came from. A wrong item, or an empty `chosen` for a group without mistakes, answers 400 in `POST /api/timed-tests`. In `start` still only `capitals` with numbers or symbols is refused, so nothing typed is lost.
- The journal line of a test gets `by: mistakes` in `practice`, and `chosen` holds the picked spots. Without `by` it is random. `v` stays 1. The page sends `trained` back as `chosen` in `start`, so a trainer started again still knows the spots; it asks for the next text with its own choice.

### Page

- The report sits in the results feature under the speed; the results feature does not import the practice feature: the app wires "start this practice".
- The report is loaded after the results are shown and never delays them.
- My mistakes stands beside Random as in the mock; the tiles show the spots and are not chosen one by one. The way is kept with the rest of the choice. It is loaded each time the choice of practice opens.
- A space in a mixed up pair is written "space".
- The size limits of the built page stay; the styles have about 230 bytes left, so new parts reuse the classes in use.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `weak-spots` | Corrected mistake | unit, slice |
| `weak-spots` | Combination with one wrong letter | unit, slice |
| `weak-spots` | Unfinished test | unit, slice |
| `weak-spots` | Skipped letter | unit, slice |
| `weak-spots` | Long pause | unit, slice |
| `weak-spots` | Too few samples in the report | slice, Vitest |
| `weak-spots` | Known weak spots | unit, slice |
| `weak-spots` | New mistakes in a well known letter | unit, slice |
| `weak-spots` | Slow letter | unit, slice |
| `weak-spots` | Learned letter | unit, slice |
| `weak-spots` | Report after a test | Vitest, Playwright |
| `weak-spots` | Only this test | slice, Vitest |
| `weak-spots` | Overlapping combinations | unit, slice |
| `weak-spots` | Report after a restart | component, real folder |
| `weak-spots` | Weak spots cannot be loaded | Vitest |
| `weak-spots` | Mixed up pair | unit, slice, Vitest |
| `practice` | Mistakes of a group | slice, Vitest |
| `practice` | Words with the mistakes | unit, slice |
| `practice` | Numbers with the mistakes | unit, slice |
| `practice` | The next text follows new mistakes | slice |
| `practice` | Too few samples | slice, Vitest |
| `practice` | No mistakes in a group | slice, Vitest |
| `practice` | One spot of the report | slice, Playwright |
| `practice` | All listed spots | Vitest, Playwright |
| `key-journal` | Recorded practice by mistakes | component, real folder |
| `key-journal` | Trainer started again before practice is typed | component, real folder, Vitest |
| `practice` | Long words | unit, slice, kept |
| `practice` | Combinations of a group | unit, slice, kept |
| `practice` | Numbers of the left hand | unit, slice, kept |
| `practice` | Brackets | unit, slice, Playwright, kept |
| `practice` | Chosen letters | unit, slice, kept |
| `practice` | Left hand | unit, slice, kept |
| `practice` | Bottom row | unit, slice, kept |
| `key-journal` | Recorded practice | component, real folder, kept |
| `key-journal` | Journal of an older version | component, real folder, kept |

## Interface mock

Agreed with the user: the report [dark](mock/weak-report-dark.png), [light](mock/weak-report-light.png); My mistakes [dark](mock/weak-practice-dark.png), [light](mock/weak-practice-light.png).

Random takes the layout of My mistakes, so nothing moves when the way changes; agreed with the user, these pictures replace those of `add-practice`: letters [dark](mock/random-letters-dark.png), [light](mock/random-letters-light.png), symbols [dark](mock/random-symbols-dark.png), [light](mock/random-symbols-light.png).

Texts of the empty states:

| Where | Too few samples | No weak spot |
| --- | --- | --- |
| Report, all tests | "Too few samples yet. Type more tests." | "No weak spots." |
| Report, this test | none | "No mistakes." |
| My mistakes | "Too few samples here yet. Practise at random first, then your mistakes appear." | "No weak spots here now." |

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Numbers and symbols | a fourth card beside letters, combinations and words | no place in the report | the user asked to train them |
| Way of picking | Random / My mistakes at the right of the groups | a separate page | every kind and group has both ways |
| My mistakes | the spots shown, not chosen one by one | tiles to tick | the program picks; one spot is started from the report |

## Risks / Trade-offs

- [A skipped or doubled letter shows as a mixed up pair] → pairs over all tests need two times; the most frequent come first.
- [A weak letter makes its combinations weak] → the report leaves out combinations that hold a listed one; both are true.
- [Reading a journal of years for one test takes a moment] → only on the switch; the results stay on the screen.
