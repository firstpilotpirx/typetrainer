## Why

In real writing a line ends with Enter, not with a space. The trainer asks for a space at the end of each line of the text, so the hand never trains Enter. The user wants to choose which of the two moves to the next line.

## What Changes

- A switch "Enter at the end of a line" under the text, off by default: with it on, the last place of each line needs Enter and shows ↵; a space there is a mistake. Between words inside a line the space stays.
- It works in tests and in practice, is hidden while the user types, and is kept for the next start of the trainer in a YAML file beside the journal.
- Enter counts in speed and accuracy like the space it stands for; the journal names it, and the report can show it among mixed up letters.

Current stage: PoC. Target stage: MVP.
Scope: the switch, the text with Enter, its record and its count.
Acceptance bar: in a browser the user turns the switch on, types a line, moves on with Enter, and after a restart of the trainer the switch is still on.
Out of scope: Enter as a weak spot or in chosen practice; a page of settings; the number of letters in a line.
Interface: web (the typing screen); the mock agreed with the user: before typing [dark](mock/enter-before-dark.png), [light](mock/enter-before-light.png); while typing [dark](mock/enter-typing-dark.png), [light](mock/enter-typing-light.png).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `typing-test`: Enter at the end of a line.
- `key-journal`: Enter in the record.
- `trainer-settings`: choices made on the page are kept in a file of the trainer.

## Impact

- The typing screen and its model on the page; two new calls and a small file for the choice; the counting only gets tests, since it already treats Enter as promised.

## Kept apart

- `add-progress-and-agent-access`: statistics over time do not depend on how a line ends; its target version moves to 0.6.0.

## Open points

None.

## Release

SemVer: MINOR — new capability.
Target version: 0.5.0.
