## ADDED Requirements

### Requirement: Practice is told apart
The journal SHALL name for each test whether it was a normal test or practice, and for practice what was trained and whether capital letters were on. Tests recorded before SHALL stay normal tests.

#### Scenario: Recorded practice
- **GIVEN** the user chose practice of the letters "r" and "b"
- **WHEN** the user types in it
- **THEN** the journal names that test practice of the letters "r" and "b"

#### Scenario: Journal of an older version
- **GIVEN** a journal with a finished test of the version before practice
- **WHEN** the trainer starts and the results of that test are asked for
- **THEN** the results are the same as before
