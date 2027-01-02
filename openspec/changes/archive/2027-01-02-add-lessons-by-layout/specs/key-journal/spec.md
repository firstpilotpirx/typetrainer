## MODIFIED Requirements

### Requirement: Lines of a growing text

For practice of mistakes the journal SHALL name every picked mistake at its start, also one without a line yet, and
the mistake and the step of every line, also of those added while the user types, before a key of that line is
recorded. Such practice SHALL count as practice everywhere, never as a normal test, its words counted like those of
any practice. A lesson SHALL also be named as one, with its capital letters and the part of a mix.
Practice of letters by steps SHALL also name the layout chosen when it was started.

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

#### Scenario: Recorded layout

- **GIVEN** the layout is Colemak and the user started the lesson of "t"
- **WHEN** the user types in it
- **THEN** the journal names Colemak with that lesson
