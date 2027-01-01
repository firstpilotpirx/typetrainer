## ADDED Requirements

### Requirement: Views of the page

The Statistics page SHALL have three views: the typing as a whole, the weak spots and the tests. It SHALL open with the
typing. The chosen period SHALL stay when the view changes. The choice between tests and practice SHALL be offered where
they are counted apart: for the typing and the list of tests.

#### Scenario: Period stays

- **GIVEN** the user chose the week in the view of the typing
- **WHEN** the user opens the weak spots
- **THEN** the weak spots of the week are shown

#### Scenario: No choice of practice for the weak spots

- **GIVEN** the Statistics page is open
- **WHEN** the user opens the weak spots
- **THEN** there is no choice between tests and practice

### Requirement: Sorted lists of the views

The user SHALL be able to sort the weak spots, the tests and the mistakes of a test by every column.

#### Scenario: Tests with the most mistakes

- **GIVEN** the tests of the month are listed
- **WHEN** the user sorts them by mistakes, the most first
- **THEN** the test with the most mistakes of all listed comes first

## MODIFIED Requirements

### Requirement: Tests and practice apart

Statistics of the typing and the list of tests SHALL count normal tests only, or on a switch practice only, never both
together, and SHALL show how many were counted. Only the view of the weak spots SHALL count both together, as
`weak-progress` says. An unfinished test SHALL NOT count.

#### Scenario: Practice does not lower the tests

- **GIVEN** the user typed tests at 40 words per minute and practice at 20
- **WHEN** the statistics of tests are shown
- **THEN** the speed is 40

#### Scenario: Practice alone

- **GIVEN** the user typed 3 tests and 2 practices today
- **WHEN** the user switches to practice
- **THEN** 2 are counted, with their own speed
