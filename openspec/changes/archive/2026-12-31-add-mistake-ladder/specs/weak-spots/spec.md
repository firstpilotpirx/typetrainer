## MODIFIED Requirements

### Requirement: Report after a test

After a test or practice, under its results, the trainer SHALL show up to 3 weak letters, combinations, words, and
numbers and symbols, each with its share of right ones and its time, when it has one. Practice by the steps of
`mistake-practice` SHALL show its trained mistakes instead.

#### Scenario: Report after a test

- **GIVEN** the user has weak spots of every kind
- **WHEN** a test ends
- **THEN** its results are shown with the weak spots over all tests under them

#### Scenario: Report after a restart

- **GIVEN** a finished test with its report shown
- **WHEN** the trainer is started again and the report is asked for
- **THEN** it is the same, for all tests and for this test

#### Scenario: Weak spots cannot be loaded

- **GIVEN** the trainer does not answer for the weak spots
- **WHEN** a test ends
- **THEN** its results stay on the screen and the report says that the weak spots could not be loaded
