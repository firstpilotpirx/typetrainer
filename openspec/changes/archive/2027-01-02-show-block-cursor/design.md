# Design

## Context

`text-to-type.tsx` gives every letter the classes of its look. The look `current` is a line of 2 px at the left side of
the letter, pulled back by the same 2 px. Tests, practice and practice by steps share this component.

## Goals / Non-Goals

**Goals:** the place to type is seen at a glance.

**Non-Goals:** movement or blinking; a choice of looks; any change to the model, the program or the journal.

## Decisions

| Question | Chosen | Why | Rejected |
| --- | --- | --- | --- |
| How the block is drawn | the look `current` gets the background `accent`, the text `on-accent` and the corners of the wrong letter | the tokens exist and are made for text on the accent colour in both looks; the page's styles do not grow | a new token or a rule of its own |
| Room | the letter keeps its own width; the line and its negative margin go | nothing can move | padding around the letter: the text would move |
| After a wrong letter | both blocks stand side by side, and neither needs to be drawn over the other | the line had to cover the end of the wrong letter; the block has its own place | keeping `relative` on the current letter |
| Enter sign | the block has the size of the smaller sign | as in the mock | a block of full height: a rule only for one letter |

### Test levels

| Capability | Scenario | Level |
| --- | --- | --- |
| `typing-test` | Next letter on the block | Playwright, design test |
| `typing-test` | Next place is a space | Playwright |
| `typing-test` | Next place is Enter | design test of Enter at the end of a line |
| `typing-test` | Block after a wrong letter | Playwright |

The program does not change, so there is no slice, component or program E2E test.

### Design pictures

The user agreed on 2027-01-02 to replace the older pictures of typing and of practice that show the line:

| Older picture in `typing-screen/` | New one |
| --- | --- |
| `typing-*` | `mock/accepted-*.png` |
| `steps-*` | `mock/steps-*.png` |
| `enter-before-*` | `mock/enter-before-*.png` |
| `enter-typing-*` | `mock/enter-typing-*.png` |

Each is the older mock with only the look of the current letter changed.

## Interface mock

Agreed with the user on 2027-01-02: [mock](mock/index.tsx), pictures [dark](mock/accepted-dark.png), [light](mock/accepted-light.png).

| What | Chosen | Rejected | Why |
| --- | --- | --- | --- |
| Mark of the place to type | 2, a solid block | the thin line; 1, a soft block; 3, a thick line below ([variants](mock/variants-dark.png)) | the user could not see where to type; the solid block is seen best, on a space too |

## Risks / Trade-offs

- [A bright block that jumps with each key may distract some users] → the user picked it from pictures; a setting is out
  of scope.
