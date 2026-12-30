## ADDED Requirements

### Requirement: Choices made on the page

The trainer SHALL keep the choices made on the page that outlast a start in a text file of its own beside the journal.
It SHALL NOT write the user's settings file. A missing or damaged file SHALL mean the normal choices, never a failed
start.

#### Scenario: First start

- **GIVEN** no choice was ever made on the page
- **WHEN** the user opens the page
- **THEN** Enter at the end of a line is off
- **AND** no file of page choices appears

#### Scenario: Changed on the page

- **GIVEN** the user has a settings file
- **WHEN** the user turns Enter at the end of a line on
- **THEN** the choice stands in the file beside the journal
- **AND** the settings file is unchanged

#### Scenario: File of page choices is damaged

- **GIVEN** the file of page choices is no valid text of its format
- **WHEN** the user starts the trainer and opens the page
- **THEN** Enter at the end of a line is off and tests work

#### Scenario: Choice cannot be kept

- **GIVEN** the file of page choices cannot be written
- **WHEN** the user turns Enter at the end of a line on
- **THEN** the text needs Enter at the end of each line, though the choice is not kept for the next start
