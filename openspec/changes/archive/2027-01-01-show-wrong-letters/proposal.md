## Why

The user wants to see the wrong letters they typed next to the place of the mistake, above or below the text.
In the user's words: "need show wrong letters above or below text; I as a user like to see wrong letters near
mistake". Seeing the typed letter beside the expected one shows at once which key was hit by mistake.

## What Changes

- While a wrong letter stands in the text, the page shows the typed letter small below the expected one. Removing the
  mistake removes it; typing another wrong letter there shows that one.
- A wrongly typed space or Enter has no letter to show, so a small sign stands for it.
- The expected text stays readable and the lines do not move.
- It works the same in tests and in both kinds of practice, which share the typing screen.

Current stage: idea. Target stage: MVP.
Scope: showing the wrongly typed letters near their mistakes in the text the user types.
Acceptance bar: after a wrong key press the user sees the typed letter directly below the expected letter, and the
text lines do not move.
Out of scope: how mistakes are counted, recorded in the journal or used to build practice; a setting to turn it off; the
wrong letters in the results.
Interface: web (the typing screen); mock agreed: [mock](mock/index.tsx), pictures [dark](mock/accepted-dark.png), [light](mock/accepted-light.png).

## Capabilities

### Modified Capabilities

- `typing-test`: the text shows each wrongly typed letter near the place of the mistake.

## Impact

- The typing page under `frontend/frontend/` and its browser tests under `frontend/e2e/`.

## Open points

None.

## Release

SemVer: MINOR — a new visible feature that breaks nothing.
Target version: 0.9.0.
