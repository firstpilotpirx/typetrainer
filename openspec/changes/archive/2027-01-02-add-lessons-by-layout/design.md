## Context

The rows of letters stand in two places of the core, both for QWERTY: the order of the lessons in
`lesson_catalogue_domain_service.rs` and the groups of `practice_catalogue_value_object.rs`. The layout is a choice made
on the page; until now only the picture of the keyboard uses it. What is passed is counted from the journal, which does
not know the layout.

## Goals / Non-Goals

**Goals:** one place in the core that knows where each letter is; the course of letters and its progress by layout.

**Non-Goals:** layouts in normal tests, weak spots or statistics; layouts of the user's own; changing the calls
`GET /api/practice` and `POST /api/tests` with `practice`, which the page does not use: their rows stay those of QWERTY.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Where the rows live | `LayoutEnum` gives its three rows of ten keys; rows, hands and order are derived from them | one table instead of two; a new layout is one entry | a list of letters for each row, hand and layout |
| Order of a row | one order of key places for each row, the one QWERTY has today: home 4 7 3 8 2 1 9 10 5 6, top 4 7 3 8 2 9 5 6 1 10, bottom 4 7 3 6 5 2 1 8 9 10 (1 is the leftmost key); signs are left out | QWERTY stays as it is; the strong fingers come first everywhere | an order of its own for each layout |
| Hands | the left five and the right five keys of each row | as the Dactyl picture splits them | |
| How the program learns the layout | the page names it in each call; without it QWERTY | a choice just made may not be kept yet, so reading the kept one could answer with the old rows | reading the kept choice in the core |
| Layout in the journal | an optional `layout` in `steps` of `test_started`, written only when a letter is trained | what is passed is counted from the journal alone; other lessons stay readable for older versions | an own file of progress |
| Lessons without a layout | count for QWERTY | their rows were those of QWERTY | count for every layout: a letter never typed there would be passed |
| Letters passed in Repeat | count for the layout chosen then | Repeat passes lessons today | |
| State "repeat" | passed in this layout and weak now; weak stays one for all layouts | normal tests do not know a layout | weak spots by layout |
| Words of a mix | those of the letters of the row in that layout; without such a word the whole list | the rule of today; the upper and lower rows of Dvorak have no or few vowels | |
| Where the choice stands | under the cards of the courses, for letters only | the user: the other courses do not go by rows | a choice for every course; a setting elsewhere |

### Replaced decision

By the user's decision, the course of letters follows the layout. This replaces item 3 of § Screen in
`docs/product/requirements.md`, "the layout chosen in the statistics only places the letters on the picture": what is
typed is still judged by the letters that arrive, whatever the layout; the chosen layout places the letters on the
picture and arranges the course of letters.

### API

Only optional fields and a new value.

| Call | Content |
| --- | --- |
| `GET /api/lessons` | optional query `layout`: `qwerty`, `colemak`, `colemak_dh`, `dvorak`; an unknown one is refused with 400 and the known ones |
| `POST /api/lessons`, `POST /api/mistake-practice` | in: optional `layout`; out: optional `layout`, given when a letter is trained |
| `POST /api/tests/{id}/keys` | `steps` takes the optional `layout` the trainer gave |
| page settings | asked: the value `dvorak` of `layout`; answered: `layout` stays as it was and says `qwerty`, the new optional `letter_layout` says `dvorak` |

### Core

- `LayoutEnum`: the value `Dvorak`, the rows, the letters of a row in the order of the lessons, the letters of a hand.
- The catalogue of practice keeps the groups of letters for each layout over one list of words; what asks for a group of
  letters names the layout. The list of words is not copied for each layout.
- `LadderStartValueObject` holds the optional layout; the writer of the next line takes the words of a mix from it.
- The progress of lessons keeps letters and mixes of letters by layout, everything else once.

### Page

- The courses ask for the lessons of the chosen layout and ask again when it changes. The choice is the one the keyboard
  picture has (`KeyboardChoice`), with the same `OptionRow` and the same list of layouts.
- The typing session names the layout when it starts a lesson or Repeat and sends back what the trainer gave.
- The keyboard picture gets the rows of Dvorak, on the standard keyboard also its signs at the ends of the rows:
  `/ =` above and `-` in the middle instead of `[ ]` and `'`.

### Older version

0.13.0 skips the start of a practice by steps that names a layout and tells so at its start; `dvorak` as the kept layout
counts as not chosen. The journal stays as it is, and the new version reads all of it again.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `lessons` | Colemak picked | unit, slice, Vitest, Playwright |
| `lessons` | Colemak-DH picked | unit, slice |
| `lessons` | Dvorak picked | unit, slice |
| `lessons` | Hands of Dvorak | unit, slice |
| `lessons` | Same layout on the keyboard | Vitest, Playwright |
| `lessons` | No layout for other courses | Vitest |
| `lessons` | Several picked before the layout changes | Vitest |
| `lessons` | Course of letters | unit, slice, Vitest |
| `lessons` | Course of combinations | unit, slice |
| `lessons` | Passed lessons of a course | unit, slice, Vitest |
| `lessons` | Mix of the home row | unit, slice |
| `lessons` | Mix of the home row of Colemak | unit, slice |
| `lessons` | Mix passed | unit, slice |
| `lessons` | Passed after a restart | component, real folder |
| `lessons` | Passed in Repeat | unit, slice |
| `lessons` | Passed lesson typed again badly | unit, slice |
| `lessons` | Passed in one layout | unit, slice |
| `lessons` | Letter typed before layouts were kept | unit, component |
| `lessons` | Combination in another layout | unit, slice |
| `keyboard-map` | Dactyl with Colemak | Vitest |
| `keyboard-map` | Colemak-DH | Vitest |
| `keyboard-map` | Dvorak | Vitest |
| `keyboard-map` | Same keyboard on both pages | Vitest |
| `keyboard-map` | Keyboard kept after a restart | Playwright |
| `key-journal` | Recorded lines | slice, component |
| `key-journal` | Counted after a restart | component, real folder |
| `key-journal` | No normal test | slice |
| `key-journal` | Recorded lesson | slice, component |
| `key-journal` | Recorded layout | slice, component |

## Interface mock

[The course of letters with the choice of the layout](mock/index.tsx), accepted by the user:
[light](mock/accepted-light.png), [dark](mock/accepted-dark.png).

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Where the choice is shown | in the course of letters only | every course | "because we have lesson by rows"; the others are "independent on it" |

## Risks / Trade-offs

- [The rows stand in the core and in the picture of the page] → a browser test picks a layout and compares both.
- [The user typed Colemak before this version] → those letters count for QWERTY; they can be typed again.
