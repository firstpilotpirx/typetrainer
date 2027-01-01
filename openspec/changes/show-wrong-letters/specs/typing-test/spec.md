## ADDED Requirements

### Requirement: Wrong letters in sight

While a wrong letter stands in the text, the typing screen SHALL show the typed letter below the expected one, in tests
and in practice. The expected letter SHALL stay readable and the text SHALL NOT move. A typed space or Enter SHALL be
shown as a sign.

#### Scenario: Wrong letter below the expected one

- **GIVEN** the text begins with "their"
- **WHEN** the user types "thri"
- **THEN** "r" is shown below the expected "e"
- **AND** the text stands where it stood before

#### Scenario: Several wrong letters in a row

- **GIVEN** the text begins with "their"
- **WHEN** the user types "tjwi"
- **THEN** "j" is shown below "h" and "w" below "e"

#### Scenario: Removed mistake

- **GIVEN** a wrong letter is shown below the expected one
- **WHEN** the user removes it with Backspace
- **THEN** no letter is shown there any more

#### Scenario: Another wrong letter at the same place

- **GIVEN** the user typed "r" instead of "e" and removed it
- **WHEN** the user types "w" there
- **THEN** only "w" is shown below the expected "e"

#### Scenario: Wrong space

- **GIVEN** the next letter stands inside a word
- **WHEN** the user presses the space bar
- **THEN** a sign of a space is shown below that letter

#### Scenario: Wrong Enter

- **GIVEN** Enter at the end of a line is on and the next letter stands inside a line
- **WHEN** the user presses Enter
- **THEN** a sign of Enter is shown below that letter

#### Scenario: Wrong letter in practice

- **GIVEN** the user types in practice
- **WHEN** the user types a wrong letter
- **THEN** that letter is shown below the expected one
