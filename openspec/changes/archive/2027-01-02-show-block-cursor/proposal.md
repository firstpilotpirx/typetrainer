## Why

The user does not see where to type: the place of the next letter is shown by a thin line before it, which is easy to
miss, above all before a space. In the user's words: "need add cursor where now cursor now i can not understand where i
type".

## What Changes

- The letter to type next stands on a solid block in the accent colour; a space and the sign of Enter do too.
- The thin line before that letter goes.
- It works the same in tests and in both kinds of practice, which share the typing screen, in the light and the dark look.

Current stage: idea. Target stage: MVP.
Scope: how the typing screen marks the place to type.
Acceptance bar: the letter, space or Enter to press next stands on a solid block, and the text lines do not move.
Out of scope: a blinking or moving cursor; a setting for its look; the keyboard picture.
Interface: web (the typing screen); mock agreed: [mock](mock/index.tsx), pictures [dark](mock/accepted-dark.png), [light](mock/accepted-light.png).

## Capabilities

### Modified Capabilities

- `typing-test`: the place to type next is marked by a solid block.

## Impact

- The typing page under `frontend/frontend/`, its browser tests and agreed pictures under `frontend/e2e/`.

## Open points

None.

## Release

SemVer: PATCH — the mark of the place to type, which was hard to see, becomes clear; nothing else changes.
Target version: 0.9.1.
