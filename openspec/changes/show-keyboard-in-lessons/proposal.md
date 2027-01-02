## Why

In a lesson the user sees only the text. Someone who learns a layout that differs from the letters printed on the keys,
such as Colemak-DH on a split keyboard, has no help on the screen to find a key and has to look it up elsewhere.

The user asked for a switch in all lessons that shows and hides a keyboard below the letters or symbols of the lesson.

The picture helps only when it looks like the keyboard under the hands. Today there are a standard keyboard and three
Dactyls; the user asked for several more popular ones, such as the Totem.

## What Changes

- The typing screen gets a switch that shows or hides a picture of the keyboard below the text: in normal tests, in the
  lessons of all 5 courses and in Repeat.
- The switch is off at first. One choice holds for lessons and Repeat and another for tests, as a test checks what is
  learned without help. Both are kept for the next start, like Enter at the end of a line.
- The switch works before and while the user types, and does not disturb what is typed.
- The picture marks the key to press next, with Shift where it is needed. A key is marked as long as it is held down, a
  wrong one in red. When the computer's layout differs from the chosen one, the key of the letter that arrived is marked.
- A letter or sign that has no key on the chosen keyboard is named below the picture, as no key can be marked.
- More keyboards: Totem, Corne 3×5 and 3×6, Ferris Sweep, Lily58, Sofle, Kyria, ErgoDox, Moonlander and Planck. Each is
  drawn in its own shape, with its columns and thumb keys, in every layout.
- The list of keyboards has groups: standard, Dactyl, other split ones, ortholinear.
- There is one keyboard view for all cases, the one of Statistics and the report. So that every sign of a lesson has a
  place there, the standard keyboard gets its row of digits, and the keys of space, Enter, Shift and the signs beside the
  letters are named, also in Statistics and the report.
- The keyboard and the layout can be chosen on the typing screen too, while the picture is shown and nothing is typed: a
  new user has no statistics yet, and so no other place to choose them. A waiting lesson of letters begins anew in the
  picked layout.

Current stage: idea. Target stage: MVP.
Scope: the typing screen of tests, lessons and Repeat, the switch and the picture under the text; more keyboards to
choose from.
Acceptance bar: in a normal test, in Repeat and in a lesson of each of the 5 courses the user turns the keyboard on and
off, sees it below the text, and sees on it the key to press next and each pressed key, in the chosen keyboard and
layout; every keyboard named above can be chosen and looks like the real one; the typing screen, Statistics and the
report draw the keyboard with the same view.
Out of scope: what the picture in Statistics and in the report counts and how it is coloured; keyboards drawn by the
user; the layers of a keyboard; reading the keyboard or its layout from the device; changing what the computer types.
Interface: web (the typing screen; the choice of the keyboard and its picture in Statistics and the report); mock agreed:
[mock](mock/index.tsx).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `typing-test`: the typing screen shows the keyboard while its switch is on, with the next and the pressed key.
- `keyboard-map`: more keyboards, in groups; the named keys beside the letters.
- `trainer-settings`: the two choices of the switch are kept.

The screen of a lesson looks like practice by steps (`lessons`), so the switch of `typing-test` covers it and `lessons`
stays as it is.

## Replaced decisions

The user's request of 2027-01-02, a switch that shows a keyboard below the letters of a lesson and later the same for
normal tests, replaces item 1 of § Screen in `docs/product/requirements.md`: "Only the text and its letters; no
keyboard on the screen while typing", and takes "a keyboard on the typing screen" out of § Out of scope for version 1.

## Impact

- The page: the typing screen and the shared keyboard picture.
- The program: new values of the kept keyboard and two more kept choices of the page.
- The change `add-lessons-by-layout` adds Dvorak to the picture and is not merged yet; this change draws every layout
  that is on `main` when it lands, Dvorak included.

## Release

SemVer: MINOR — a new switch and new keyboards; nothing is taken away.
Target version: 0.15.0.
