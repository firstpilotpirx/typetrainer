## ADDED Requirements

### Requirement: Kept choice of the keyboard below the text

The trainer SHALL keep, with the other choices made on the page, whether the keyboard is shown in lessons and Repeat, and
whether it is shown in tests. Each SHALL be off until the user turns it on.

#### Scenario: Two separate choices

- **GIVEN** the user turned the keyboard on in a lesson
- **WHEN** the trainer is started again
- **THEN** the keyboard is on for lessons and off for tests
- **AND** the other choices are as they were

#### Scenario: Choices from before this one

- **GIVEN** the file of page choices was written before the keyboard could be shown below the text
- **WHEN** the user opens the page
- **THEN** the keyboard is off for lessons and for tests and the other choices are kept

#### Scenario: New keyboard kept

- **GIVEN** the user picked the Totem
- **WHEN** the trainer is started again
- **THEN** the keyboard is the Totem
