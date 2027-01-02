## Context

`shared/keyboard` draws two kinds of keyboards by two components with sizes of their own. The typing screen has no
picture. What the page keeps (`PageChoices`, `page-settings.yaml`) holds Enter at the end of a line, the keyboard and the
layout. The session knows each press and release, but shows only what stands in the text.

## Goals / Non-Goals

**Goals:** one picture for the typing screen, Statistics and the report; a new keyboard is one entry of data.

**Non-Goals:** layers, keyboards drawn by the user, the real places of space, Enter and Shift on a keyboard the user
programmed; a picture that reacts to keys in Statistics.

## Decisions

| Question | Chose | Why | Rejected |
| --- | --- | --- | --- |
| Where the picture is shown | tests, lessons and Repeat | the user added tests; Repeat trains by the steps of a lesson | lessons only |
| Kept choices | two: lessons with Repeat, and tests; both off at first | a test checks what is learned without help | one choice for all |
| How a keyboard is described | a list of keys with place, size, turn and sign; a split one as its left half, which is mirrored; the row slots take their signs from the layout | every shape by one component; `mock/shapes.ts` is the agreed data | a component for each keyboard |
| The Dactyls | the same data | one view | keeping `DactylBoard` beside the new one |
| Shape of the three Dactyls | the little finger half a key lower, the other columns almost level; the thumb keys turned by 15, 27 and 38 degrees, the first one below the gap between "v" and "b" | the user sent a photo of the real one; it stays out of the public repository | the straight thumb row of today; the new shape for the 3×5 alone |
| Signs beside the letters | by the layout: the ends of the rows on the standard keyboard, the outer column on a split one | every sign of a lesson has a key on the standard keyboard | no signs: symbols could not be marked |
| Space, Enter, Shift on split keyboards | usual places: space left and Enter right under the thumb, Shift in the outer columns or, without them, under the thumb | the program cannot know how the user programmed them | asking the user for each key |
| Which Shift is marked | the one of the other hand | touch typing | both |
| Sign with Shift | the US pairs (`?` is Shift and `/`) in every layout | the layouts keep the US pairs | asking the system |
| Sign without a key | no mark, a line below names it; the line keeps its place when empty | the picture does not jump | a made-up key |
| Which key is marked as pressed | the key of the letter that arrived; Shift by its side; Backspace where it has a key | the page knows only the letter (`docs/product/requirements.md`, § Screen 3) | the place of the pressed key on a US keyboard: wrong when the keyboard changes the layout inside |
| Right or wrong | the letter against the expected one at the press; it stays so until the release | the text moves on at once | judging again at the release |
| Colours | next key accent, as the block in the text; held right success, held wrong danger, mixed 45 % into the surface; a held key covers the mark of the next one | the same meaning as in the text | |
| Keyboard and layout before typing | beside the switch, only with the picture; their place stays while typing | a new user sees no picture in Statistics yet, so there was no place to choose; nothing moves at the first letter | choosing only in Statistics |
| Layout picked while a lesson or Repeat with letters waits | the session asks for the same lesson again in the picked layout | rows, hands and what is passed go by the layout named at the start (`add-lessons-by-layout`); nothing is typed yet, so nothing is lost | keeping the text: QWERTY rows under a Colemak picture, counted for QWERTY; no choice there |
| A list of 14 keyboards | the native list with groups | works by keyboard and screen reader | a page of pictures |

### API

Only new fields and values.

| Call | New |
| --- | --- |
| `GET /api/page-settings` | `keyboard_in_lessons`, `keyboard_in_tests`: yes or no, always given |
| `PUT /api/page-settings` | the same two, optional; left out means unchanged |
| `PUT /api/page-settings`, `keyboard` | `totem`, `corne_3x5`, `corne_3x6`, `ferris_sweep`, `lily58`, `sofle`, `kyria`, `ergodox`, `moonlander`, `planck` |
| `GET /api/page-settings` | `keyboard` stays as it was and says `standard` for these; the new optional `keyboard_shape` names them, as `letter_layout` does for Dvorak, since a new value in an answer breaks the contract |

### Page

- `shared/keyboard` holds the data of the shapes, the signs by layout, the sign-to-key rule and one picture. The picture
  takes what each key looks like: in Statistics and the report a letter with numbers is a button, on the typing screen
  every key is only drawn, with the marks.
- The halves stay groups named "Left half" and "Right half", other keyboards one group "Rows". The next keys are marked
  for a screen reader as current; held ones carry `right` or `wrong`.
- The typing session keeps the held keys by key code, from press to release, and forgets them with a new test and when
  the window loses the focus or is hidden. What the journal gets stays as it is.
- The switch, the layouts and the list give the focus back at once, like the switch for Enter: the next key is a letter
  of the test and never picks another keyboard.
- The script may grow: the limits in `.size-limit.json` stay; the data is written short.

### Program

The two choices go through the value objects of the page settings, the record of the file and the two messages, as the
choice for Enter does.

### Older version

0.14.0 does not know the two new lines of the file of page choices and so counts the file as damaged: its choices are
the normal ones until the new version runs again or the user chooses anew. Nothing else is touched.

### Dependencies

`add-lessons-by-layout` adds Dvorak to the page settings and to the picture, and edits `boards.ts`, which this change
rewrites. This change is built after it, so that every keyboard is drawn in all 4 layouts.

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `typing-test` | Right and wrong letters | Vitest |
| `typing-test` | Corrected letter | Vitest |
| `typing-test` | Time left in a long test | Vitest |
| `typing-test` | Keyboard turned on in a lesson | Vitest, Playwright |
| `typing-test` | Keyboard off at first | Vitest |
| `typing-test` | Turned on while typing | Vitest, Playwright |
| `typing-test` | One choice for lessons and Repeat | Vitest |
| `typing-test` | Tests have their own choice | Vitest |
| `typing-test` | Keyboard still on after a restart | Playwright |
| `typing-test` | Chosen in a lesson | Vitest, Playwright |
| `typing-test` | Layout picked in a mix of letters | Vitest, Playwright |
| `typing-test` | Layout picked in a test | Vitest |
| `typing-test` | Typing right after a choice | Vitest, Playwright |
| `typing-test` | No choice while typing | Vitest |
| `typing-test` | Next letter | Vitest, Playwright |
| `typing-test` | Capital letter | Vitest |
| `typing-test` | Symbol with Shift | Vitest |
| `typing-test` | Space is next | Vitest |
| `typing-test` | Sign without a key | Vitest |
| `typing-test` | Right key held | Vitest, Playwright |
| `typing-test` | Key released | Vitest, Playwright |
| `typing-test` | Wrong key | Vitest |
| `typing-test` | Another layout on the computer | Vitest |
| `typing-test` | Two keys at once | Vitest |
| `typing-test` | Page left with a key held | Vitest |
| `keyboard-map` | Keyboard of a period | Vitest, Playwright |
| `keyboard-map` | Letter with too few samples | slice, Vitest |
| `keyboard-map` | Nothing to show yet | slice, Vitest |
| `keyboard-map` | Dactyl with Colemak | Vitest |
| `keyboard-map` | Colemak-DH | Vitest |
| `keyboard-map` | Same keyboard on both pages | Vitest, Playwright |
| `keyboard-map` | Keyboard kept after a restart | component, Playwright |
| `keyboard-map` | Dvorak | Vitest |
| `keyboard-map` | Totem | Vitest |
| `keyboard-map` | Number of keys | Vitest |
| `keyboard-map` | Layout on a new keyboard | Vitest |
| `keyboard-map` | Groups of the list | Vitest |
| `keyboard-map` | Every sign on the standard keyboard | Vitest |
| `keyboard-map` | Shift without outer columns | Vitest |
| `trainer-settings` | Two separate choices | slice, component |
| `trainer-settings` | Choices from before this one | component |
| `trainer-settings` | New keyboard kept | component |

## Interface mock

[A lesson with the keyboard below its text](mock/index.tsx), accepted by the user: before typing
[light](mock/accepted-light.png), [dark](mock/accepted-dark.png); while typing [light](mock/typing-light.png),
[dark](mock/typing-dark.png); every keyboard [light](mock/boards-light.png), [dark](mock/boards-dark.png); the Dactyls
[light](mock/dactyls-light.png), [dark](mock/dactyls-dark.png).

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| The whole look | as in the mock | none | accepted at the first show |
| Shape of the Dactyls | the little finger lower, the thumb keys on a curve, the first one between "v" and "b" | straight columns of thumb keys | the user, with a photo: "better by picture", "first key by big fingers between v and b", "placed by curve" |
| Which Dactyls | all three | the 3×5 alone | "all dactyl need like this" |
| Height of the curve | close under the lowest row | a gap of half a key | "close to main keyboard" |

The user agreed in the same form to replace the older pictures: the keyboards of Statistics and the report, which get a
row of digits and named keys, and the row under the hint, which gets a second switch. Those pictures are taken anew from
the program, after a look that only the keyboard and that row differ from the old ones.

## Risks / Trade-offs

- [The user's split keyboard has space or Shift elsewhere] → the letters are right; the README says that the places of
  these keys are the usual ones.
- [A large keyboard is wider than a small window] → the picture scrolls inside its frame, as in Statistics.
- [A release that never arrives keeps a key marked] → losing the focus clears all marks; a new press of the key too.
