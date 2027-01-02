# key-journal Specification

## Purpose

Keep every key press and release of every test in one file on the user's own disk, so that all statistics can be
counted from it, now and later.

## Requirements

### Requirement: Every key is recorded

The trainer SHALL record every key press and release inside a test, and only there: time, expected letter, typed
letter, word, position in the word, test, mode, and whether it corrects a mistake. The press of a letter after the end
of the whole text has no expected letter and SHALL NOT be recorded.

#### Scenario: Finished test

- **GIVEN** the user typed letters, a mistake and its correction in a test
- **WHEN** the test ends
- **THEN** the journal holds each press and release in the order typed
- **AND** the mistake stays in it beside its correction

#### Scenario: Keys outside a test

- **GIVEN** the results of a test are shown
- **WHEN** the user presses letters
- **THEN** the journal does not grow

### Requirement: Journal only grows

The journal SHALL be a file on the user's computer, outside the repository and the browser. The trainer SHALL only add
to it, and only the user SHALL be able to read it.

#### Scenario: Restart

- **GIVEN** a journal with a finished test
- **WHEN** the trainer is started again and another test is typed
- **THEN** the journal still holds the first test unchanged, followed by the second

#### Scenario: Other place

- **GIVEN** the settings name another folder for the journal
- **WHEN** a test is typed
- **THEN** the journal is written in that folder

### Requirement: Nothing typed is lost

A test cut short SHALL keep what was typed and SHALL count as unfinished.

#### Scenario: Page closed during a test

- **GIVEN** the user is typing a test
- **WHEN** the user closes the page
- **THEN** the journal holds the keys typed before
- **AND** the test counts as unfinished

#### Scenario: Trainer stops for a moment

- **GIVEN** the user is typing a test
- **WHEN** the trainer stops and starts again before the test ends
- **THEN** the journal holds every key of the test once

#### Scenario: Broken last line

- **GIVEN** the journal ends with a line cut in the middle
- **WHEN** the trainer starts and another test is typed
- **THEN** the trainer works and every whole line stays readable

#### Scenario: Journal cannot be written

- **GIVEN** the journal's folder cannot be written
- **WHEN** the user starts the trainer
- **THEN** the start fails and names the folder and the setting

### Requirement: Practice is told apart

The journal SHALL name for each test whether it was a normal test or practice, and for practice what was trained,
whether capital letters were on and whether it was random or by mistakes. Practice recorded before SHALL stay random,
and tests normal tests. Practice by the steps of `mistake-practice` SHALL be named by its mistakes and steps instead:
it is by mistakes and without capital letters, but for a lesson of `lessons`.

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
