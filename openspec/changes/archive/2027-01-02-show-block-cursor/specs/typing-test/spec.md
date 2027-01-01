## ADDED Requirements

### Requirement: Place to type in sight

The typing screen SHALL mark the one place to type next, in tests and in practice, by a solid block behind the whole
letter. A space and the sign of Enter SHALL be marked the same way. The letter on the block SHALL stay readable and the
text SHALL NOT move when the block does.

#### Scenario: Next letter on the block

- **GIVEN** the text begins with "their"
- **WHEN** the user types "th"
- **THEN** "e" stands on the block and no other letter does
- **AND** the text stands where it stood before

#### Scenario: Next place is a space

- **GIVEN** the next place of the text is a space
- **WHEN** the user looks at the text
- **THEN** the block fills the place of the space

#### Scenario: Next place is Enter

- **GIVEN** Enter at the end of a line is on
- **WHEN** the user types the last letter of a line
- **THEN** the sign of Enter stands on the block

#### Scenario: Block after a wrong letter

- **GIVEN** the text begins with "their"
- **WHEN** the user types "thx"
- **THEN** "i" stands on the block beside the wrong letter
