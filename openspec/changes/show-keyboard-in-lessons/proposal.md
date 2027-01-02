## Why

In a lesson the user sees only the text. Someone who learns a layout that differs from the letters printed on the keys,
such as Colemak-DH on a split keyboard, has no help on the screen to find a key and has to look it up elsewhere.

The user asked for a switch in all lessons that shows and hides a keyboard below the letters or symbols of the lesson.

The picture helps only when it looks like the keyboard under the hands. Today there are a standard keyboard and three
Dactyls; the user asked for several more popular ones, such as the Totem.

## What Changes

- Every lesson gets a switch that shows or hides a picture of the keyboard: letters, N-grams, words, numbers and symbols.
- The picture stands below the text of the lesson.
- The picture shows the keyboard and the layout the user chose, the same choice as everywhere else.
- The switch works before and while the lesson is typed, and does not disturb what is typed.
- More popular keyboards can be chosen beside the standard one and the Dactyls 3×5, 3×6 and 4×6: the Totem, and others
  listed in the open points. Each is drawn in its own shape, with its columns and thumb keys, in every layout.
- The new keyboards can be chosen wherever the keyboard is chosen today, so Statistics and the report show them too.
- Normal tests get the same switch and the same keyboard below their text.
- In tests and in lessons the picture highlights the key to press next.
- While the user types, the picture shows each key they press: the key is marked as long as it is held down.
- There is one keyboard view for all cases: the one Statistics and the report already have. Lessons show that same view,
  and every new keyboard is drawn in its style. No second view is made.

Current stage: idea. Target stage: MVP.
Scope: the typing screen of lessons and of normal tests, the switch and the picture under the text; more keyboards to choose from.
Acceptance bar: in a normal test and in a lesson of each of the 5 courses the user turns the keyboard on and off, sees it
below the text, and sees on it the key to press next and each pressed key, in the chosen keyboard and layout; the Totem and every other keyboard agreed can be chosen and looks like the real one;
lessons, tests, Statistics and the report draw the keyboard with the same view.
Out of scope: what the picture in Statistics and in the report counts and how it is coloured; keyboards
drawn by the user; reading the keyboard or its layout from the device; changing what the computer types.
Interface: web (the typing screen of a lesson and of a test; the choice of the keyboard and its picture in Statistics and the report).

## Capabilities

### Modified Capabilities

- `lessons`: the switch and the keyboard on the screen of a lesson.
- `typing-test`: the typing screen shows the keyboard while the switch is on, with the next and the
  pressed key.
- `keyboard-map`: the picture is also shown in a lesson and in a test; more keyboards.
- `trainer-settings`: the new keyboards are kept values; the choice of the switch is kept, if the open point below is
  settled so.

## Replaced decisions

The user's request replaces, for lessons and normal tests, item 1 of § Screen in `docs/product/requirements.md`: "Only the text and
its letters; no keyboard on the screen while typing."

## Impact

- The page: the typing screen and the shared keyboard picture.
- The program: new values of the kept keyboard, and one more kept choice of the page, if it is kept.
- The change `add-lessons-by-layout`, running when this was filed, adds Dvorak to the picture and the choice of the
  layout to the course of letters; this change uses both as they are on `main` when it starts.

## Open points

- Is the switch on or off at first? Proposed: off, so the screen stays as it is until the user wants the keyboard.
- Is the choice kept for the next start, and is it one for lessons and tests? Proposed: kept like Enter
  at the end of a line; one choice for lessons and one for tests, as a test checks what is learned without help.
- Does a wrong key look different from a right one when pressed? Proposed: yes, a wrong one is red, and the mark of the
  key to press next differs from both.
- Which key is marked when the computer's layout differs from the chosen one? Proposed: the key of the letter that
  arrived, as the page knows only the letter.
- Does it show the signs that need Shift, for the lessons of symbols and for capital letters? Proposed: yes, with Shift
  marked too.
- Does Repeat get the switch as well? Proposed: yes, as tests and lessons have it.
- Which keyboards besides the Totem? Proposed: Corne (3×6 and 3×5), Ferris Sweep, Lily58, Sofle, Kyria, ErgoDox and
  Moonlander, and the ortholinear Planck.
- How are they chosen when there are so many? Proposed: the list of today, in groups: standard, Dactyl, other split ones,
  ortholinear.

## Release

SemVer: MINOR — a new switch and new keyboards; nothing changes for a user who leaves it off.
Target version: 0.15.0.
