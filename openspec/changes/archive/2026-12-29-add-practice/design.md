## Context

The typing component makes tests of random words, records them and counts results. The journal already writes `mode: normal` for each test. The page has one screen; the menu holds only Test.

## Goals / Non-Goals

**Goals:** the Practice page of the agreed mock with its Random way; texts made in the core; practice told apart in the journal.

**Non-Goals:** My mistakes (`add-weak-spot-report`): its switch is not shown until it works.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Where texts are made | a domain service in the typing component's core beside `WordChoicePolicy` | same list, same random source, same journal | a new component: it would share all of its data |
| Combinations offered | counted from the active word list at start, 12 per size, ties by the alphabet | follows the user's own list; a fixed table would promise words the list lacks | a table of English letter statistics |
| Rows and hands | the US QWERTY places | the words are English | reading the layout: the browser gives it only in some browsers |
| Too few words for a row or hand | fill up to 100 with the words that have the largest share of its letters | the home row has 23 words, the bottom row none; a text of so few words is learned by heart | letters without words: no transfer to real typing |
| Warm-up | letters: groups of 4 random trained letters; combinations: the combination itself as a group; symbols: groups of 4 random trained symbols; a fifth of the text's words, at most 20 groups | short; a long test would else drill for a minute | a separate step with its own clock |
| Numbers and symbols | in this change, by the user's decision; the line "Languages other than English, digits, punctuation, code" in `docs/product/requirements.md` loses digits and punctuation | asked for in the chat: "нужны режимы тренировки цифр и спецсимволов" | a change of its own: same page, same text service |
| Symbols offered | punctuation `. , ; : ! ? ' " -`; brackets `( ) [ ] { } < >`; signs `@ # $ % & * _ + = / \ \| ~ ^` and the backquote | every symbol key of a US keyboard | code samples |
| Symbols in words | each symbol has its place: after a word, around it as a pair, between two words, before or after a number; a chosen bracket brings its pair | trains the hand in the order real writing has | symbols alone |
| Symbols typed with Option | a key with Option and no Cmd or Ctrl that gives one character is that character, right or wrong; this replaces the foundation's rule that a key pressed with Alt is `Other`. A key `Dead` is the expected symbol when that is one a dead key can give, else `Other` | brackets need Option on many layouts, and the layout must not matter | US layout only |
| Words of the list with capitals | practice makes them small first | "the others hold none" must hold for an own list too | the list as it is |
| Capital letters | a yes/no of the practice; each word gets a capital first letter with a chance of one in three | "включаешь, и оно показывает периодически большие буквы" | fixed ways abc, Abc, ABC |
| Mode in the journal | `mode: practice` and `practice`: `what` (`letters`, `combinations`, `words`, `numbers`, `symbols`), `group`, `chosen` (empty for the whole group), `capitals`; `v` stays 1, since old lines read as before | one more fact on the line that already names the mode | a line type of its own |
| Recent words | only normal tests feed them | practice repeats words on purpose | one memory for both |
| The way of picking | the page shows no switch between Random and My mistakes yet | a switch with one side is noise | a disabled switch |

### API

| Call | Body | Answer |
| --- | --- | --- |
| `GET /api/practice` | none | for each of the five kinds: the groups, each with `id`, `items` (letters, combinations, digits or symbols; empty for words) and `available` |
| `POST /api/timed-tests` | `seconds`, and optionally `practice`: `what`, `group`, `chosen`, `capitals` | as before |

- Every call the page of 0.2.0 makes stays valid: `practice` is optional, no field, limit or path changes (R-171). `POST /api/tests` stays as it is, without practice.
- `start` of the first key batch carries `practice` too, so a trainer started again still knows it.
- In `POST /api/timed-tests` an unknown group, an item outside its group, `capitals` with numbers or symbols, or a group with no word answers 400 with the reason in `message`. In `start` only `capitals` with numbers or symbols is refused: the word list may have changed since the text was given, and nothing typed is lost.

### Page

- The menu gets Practice. It opens the choice; Start opens the typing screen with "Practice: home row" (or the chosen letters) beside the choice of length.
- The choice lives in the page while it is open; a reload starts with letters, all.
- Keys outside a test do nothing on the choice page; Tab moves the focus there.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `practice` | Groups of combinations | unit, slice |
| `practice` | Group without words | slice, Vitest |
| `practice` | Chosen letters | unit, slice |
| `practice` | Combinations of a group | unit, slice |
| `practice` | Left hand | unit, slice |
| `practice` | Bottom row | unit, slice |
| `practice` | Long words | unit, slice |
| `practice` | Numbers of the left hand | unit, slice |
| `practice` | Brackets | unit, slice, Playwright |
| `practice` | Symbol typed with Option | Vitest |
| `practice` | Wrong symbol typed with Option | Vitest |
| `practice` | Dead key | Vitest |
| `practice` | Capitals on | unit, slice |
| `practice` | Small letter for a capital one | Vitest |
| `practice` | No capitals for numbers and symbols | slice, Vitest |
| `practice` | New practice text | Playwright |
| `practice` | Back to the choice | Playwright |
| `practice` | Practice leaves tests alone | unit, slice |
| `key-journal` | Recorded practice | component, real folder |
| `key-journal` | Journal of an older version | component, real folder |

## Interface mock

The Practice page, agreed with the user, [dark](mock/practice-random-dark.png) and [light](mock/practice-random-light.png); the switch Random / My mistakes of the pictures comes with `add-weak-spot-report`. Added in later rounds: [numbers and symbols](mock/practice-symbols-dark.png) ([light](mock/practice-symbols-light.png)), [capitals](mock/practice-capitals-dark.png) ([light](mock/practice-capitals-light.png)).

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Order of the choice | what to train first, how to pick apart from it | one list of modes | each of letters, combinations and words can be random or by mistakes |
| Groups of letters | rows and hands | single letters only | the user asked for rows and hands |
| Capitals | one switch, now and then a capital | three ways abc, Abc, ABC | "включаешь и оно показывает периодически большие буквы" |
| Sizes of combinations | 2 to 5 | 2 to 4 | the list has 11 combinations of 5 letters with 20 words or more |

## Risks / Trade-offs

- [A wrong dead key counts as right] → the browser does not name the symbol of a dead key; the user would be stuck otherwise.
- [Counting combinations of a long own list slows the start] → 5000 words take milliseconds; counted once.
- [The home row fills up with words that hold other letters] → stated in the spec; the warm-up stays pure.
