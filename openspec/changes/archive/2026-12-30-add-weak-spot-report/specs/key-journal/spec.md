## MODIFIED Requirements

### Requirement: Practice is told apart

The journal SHALL name for each test whether it was a normal test or practice, and for practice what was trained,
whether capital letters were on and whether it was random or by mistakes. Practice recorded before SHALL stay random. Tests recorded before SHALL stay normal tests.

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
