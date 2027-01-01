## Why

The user wants to see the wrong letters they typed next to the place of the mistake, above or below the text.
In the user's words: "need show wrong letters above or below text; I as a user like to see wrong letters near
mistake". Seeing the typed letter beside the expected one shows at once which key was hit by mistake.

## What Changes

- When the user types a wrong letter, the page shows that typed letter near the mistake, above or below the
  expected letter in the text.
- The expected text stays readable: the wrong letter is an addition beside it, not a replacement.

Current stage: idea. Target stage: MVP.
Scope: showing the wrongly typed letters near their mistakes in the text the user types.
Acceptance bar: after a wrong key press the user sees the typed letter directly above or below the expected
letter, and the text lines do not move.
Out of scope: how mistakes are counted, recorded in the journal or used to build practice.
Interface: web.

## Capabilities

### Modified Capabilities

- `typing-test`: the text shows each wrongly typed letter near the place of the mistake.

## Impact

- The typing page under `frontend/frontend/` and its browser tests under `frontend/e2e/`.

## Open points

- Above or below the text: the user accepts either. Proposed: below the expected letter; settle it on a mock at
  design.
- Several wrong presses at one place: proposed to show the last wrong letter only.
- After the mistake is corrected: proposed to remove the wrong letter when the user erases it, and keep it while
  the mistake stays in the text.
- A wrong space or Enter has no visible letter: proposed to show a small sign for it.
- Practice texts: proposed to show wrong letters there the same way as in a normal test; if so, the specs stage
  checks whether `practice` and `mistake-practice` need a change too.
- Turning it off: proposed to have no setting in this change.

## Release

SemVer: MINOR — a new visible feature that breaks nothing.
Target version: 0.9.0.
