## MODIFIED Requirements

### Requirement: Practice is told apart

The journal SHALL name for each test whether it was a normal test or practice, and for practice what was trained,
whether capital letters were on and whether it was random or by mistakes. Practice recorded before SHALL stay random.
Tests recorded before SHALL stay normal tests. Practice by the steps of `mistake-practice` SHALL be named by its
mistakes and steps instead: it is always by mistakes and without capital letters,
unless it is a lesson of `lessons`, which names its capital letters itself.

#### Scenario: Recorded practice

- **GIVEN** the user chose practice of the letters "r" and "b"
- **WHEN** the user types in it
- **THEN** the journal names that test practice of the letters "r" and "b"

#### Scenario: Journal of an older version

- **GIVEN** a journal with a finished test of the version before practice
- **WHEN** the trainer starts and the results of that test are asked for
- **THEN** the results are the same as before

#### Scenario: Recorded practice by mistakes

- **GIVEN** the trainer picked "r" and "b" for practice of letters by mistakes
- **WHEN** the user types in it
- **THEN** the journal names that test practice by mistakes of the letters "r" and "b"

#### Scenario: Trainer started again before practice is typed

- **GIVEN** practice by mistakes of "r" and "b" is shown and the trainer is started again
- **WHEN** the user types in it
- **THEN** the journal still names "r" and "b" as trained

### Requirement: Lines of a growing text

For practice of mistakes the journal SHALL name every picked mistake at its start, also one without a line yet, and the
mistake and the step of every line, also of those added while the user types, before a key of that line is recorded.
Such practice SHALL count as practice everywhere, never as a normal test, and its words SHALL be counted like those of
any practice. For a lesson the journal SHALL also name that it is one, whether capital letters were on, and for a mix its
part.

#### Scenario: Recorded lines

- **GIVEN** the user typed four lines of practice of mistakes
- **WHEN** the practice ends
- **THEN** the journal names the mistake and the step of each line and holds the keys of all four

#### Scenario: Counted after a restart

- **GIVEN** a journal with a finished practice of mistakes
- **WHEN** the trainer is started again
- **THEN** its results, its trained mistakes and its samples are the same as before

#### Scenario: No normal test

- **GIVEN** the user finished only practice of mistakes today
- **WHEN** the user opens the statistics of the day
- **THEN** there is no normal test, and one practice under Practice

#### Scenario: Recorded lesson

- **GIVEN** the user started the mix of the home row
- **WHEN** the user types in it
- **THEN** the journal names that practice a lesson and the mix of the home row
