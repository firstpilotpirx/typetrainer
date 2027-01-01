## ADDED Requirements

### Requirement: Weak spots and corrections by command

The statistics command SHALL print, when asked, the progress of the weak spots of a period or its numbers of correction
with its tests, as JSON and with the numbers of the page. The agent skill SHALL tell when to ask for each.

#### Scenario: Progress of the weak spots

- **GIVEN** a journal of several months
- **WHEN** the agent asks for the weak spots of the month
- **THEN** the command prints the same counts and shares as the page shows

#### Scenario: Corrections of a period

- **GIVEN** a journal of several months
- **WHEN** the agent asks for the tests of the week
- **THEN** the command prints the numbers of correction of the week and its tests, the newest first
