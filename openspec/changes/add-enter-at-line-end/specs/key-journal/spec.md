## ADDED Requirements

### Requirement: Enter in the journal

Where the text needs Enter, the journal SHALL hold Enter as the expected letter, and as the typed one when the user
pressed it. The report SHALL be able to show Enter among mixed up letters, named "Enter", but SHALL NOT list it as a
weak spot.

#### Scenario: Recorded Enter

- **GIVEN** Enter at the end of a line is on
- **WHEN** the user types a line and presses Enter
- **THEN** the journal holds Enter as expected and as typed at the end of that line

#### Scenario: Enter is no weak spot

- **GIVEN** the user often pressed the space bar where Enter was needed
- **WHEN** the report is shown
- **THEN** Enter typed as a space is among the mixed up letters
- **AND** Enter is not among the numbers and symbols
