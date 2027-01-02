## Why

The course of letters is arranged by the rows of a QWERTY keyboard, whatever layout the user types on. On Colemak,
Colemak-DH or Dvorak its "home row" teaches keys that are not on the home row, so the course cannot be used to learn
such a layout. ![The course of letters today, by QWERTY rows](assets/064f541486c7.png)

## What Changes

- The course of letters shows a choice of the layout: QWERTY, Colemak, Colemak-DH or Dvorak. It is shown for letters
  only and is the same choice as that of the keyboard picture.
- The rows, the hands, their mixes and the order of the lessons follow the chosen layout.
- Dvorak is new, in the lessons and on the keyboard picture.
- What is passed in the course of letters counts for each layout on its own. Lessons typed before this version count for
  QWERTY, whose rows they had.

Current stage: idea. Target stage: MVP.
Scope: the course of letters by layout, its progress by layout, Dvorak.
Acceptance bar: the user picks any of the 4 layouts in the course of letters, types the mix of its real home row, and
finds what is passed in each layout after a restart.
Out of scope: layouts of the user's own; signs that stand among the letters, such as ";" on the home row of QWERTY;
combinations, words, numbers and symbols, which do not depend on the layout; changing what the computer types.
Interface: web (Courses with letters open; the choice of the layout at the keyboard picture gets Dvorak); mock agreed:
[mock](mock/index.tsx).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `lessons`: rows, hands, order and progress of the letters by layout; the choice of the layout.
- `keyboard-map`: Dvorak.
- `key-journal`: a lesson of letters names its layout.

## Impact

- The page: the screen of courses and the list of layouts.
- The program: the parts of the course of letters, the progress of lessons, a new optional field of the API and of the
  journal, a new value of the kept layout.
- A version before this one reads the kept layout Dvorak as not chosen.

## Release

SemVer: MINOR — new lessons and a new layout; nothing is taken away.
Target version: 0.14.0.
