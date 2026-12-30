## Why

The weak letters are shown only as lists. A list does not show which fingers and rows are weak, so the user cannot see at a glance where the hands go wrong. The user types on a split keyboard with columns (Dactyl 3×5) and wants the letters at the places of that keyboard, in the layout they use.

## What Changes

- A picture of the keyboard with every letter at its place: the redder a key, the weaker the letter, by accuracy or, on a switch, by speed. It stands on the Statistics page and under the weak spots after a test.
- Keyboards to choose from: standard, Dactyl 3×5, 3×6 and 4×6. Layouts: QWERTY, Colemak and Colemak-DH. Both choices are kept for the next start.
- A click on a letter shows its progress on the Statistics page and starts its practice after a test.

Current stage: PoC. Target stage: MVP.
Scope: the picture on two pages, the two kept choices, the numbers of every letter in the report after a test.
Acceptance bar: the user picks Dactyl 3×5 and Colemak once, sees both pages with that keyboard, also after a restart, and the reddest keys are the weakest letters.
Out of scope: a keyboard on the typing screen; digits and symbols with numbers; own layouts and shapes; which finger types a key.
Interface: web (the Statistics page and the results); mock agreed: Statistics [dark](mock/index-dark.png), [light](mock/index-light.png); after a test [dark](mock/report-dark.png), [light](mock/report-light.png); the other keyboards [dark](mock/boards-dark.png), [light](mock/boards-light.png).

## Capabilities

### New Capabilities

- `keyboard-map`: the letters on a picture of the user's keyboard, coloured by accuracy or speed.

### Modified Capabilities

- `trainer-settings`: the keyboard and the layout are choices made on the page.

## Impact

- The calls of the page's choices and of the weak spots grow by new fields; the counting gives every letter, not only the weak ones.
- The user agreed that the older pictures of these two pages are replaced by new ones with the keyboard.

## Open points

None.

## Release

SemVer: MINOR — new capability.
Target version: 0.7.0.
