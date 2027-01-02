# keyboard-map Specification

## Purpose

Show every letter at its place on a picture of the user's own keyboard, coloured by how well it goes, so that the user
sees at a glance which fingers and rows are weak.

## Requirements

### Requirement: Letters on the keyboard

The Statistics page and the report after a test, but not after practice by the steps of `mistake-practice`, SHALL show
a keyboard with every letter at its place. A letter with enough samples SHALL show its share of right ones; one without
SHALL stay plain, except in the report of one test, where every typed letter is shown. While no letter with a key can
be shown, no keyboard SHALL be drawn. Digits, symbols and the keys of the thumbs SHALL be drawn without numbers.

#### Scenario: Keyboard of a period

- **GIVEN** the user typed "r" right in 88 % of many cases this month
- **WHEN** the statistics of the month are shown
- **THEN** the key "r" shows 88 %, as the table of letters does

#### Scenario: Letter with too few samples

- **GIVEN** the user typed "q" 3 times in the period and other letters often
- **WHEN** the keyboard is shown
- **THEN** the key "q" is plain, without a number, and a click on it does nothing

#### Scenario: Nothing to show yet

- **GIVEN** no letter has enough samples
- **WHEN** the statistics or the report are shown
- **THEN** there is no keyboard

### Requirement: Colour of a key

A key SHALL be the redder the weaker its letter: by the share of right ones, or on a switch by the speed, which the keys
then show instead. By accuracy a key SHALL be plain from 98 % on and fully red from 86 % down. By speed it SHALL be
plain from the average speed of the shown letters on and fully red from half of it down.

#### Scenario: Weakest letter by accuracy

- **GIVEN** "b" is right in 86 %, "g" in 95 % and "e" in 99 %
- **WHEN** the keyboard is shown
- **THEN** "b" is redder than "g" and "e" is plain

#### Scenario: Switched to speed

- **GIVEN** "p" is right in 99 % and typed at half the average speed
- **WHEN** the user switches the keyboard to speed
- **THEN** "p" is fully red and shows its words per minute

### Requirement: Keyboards and layouts

The user SHALL choose the keyboard: standard, Dactyl 3×5, Dactyl 3×6 or Dactyl 4×6, and the layout: QWERTY, Colemak,
Colemak-DH or Dvorak. Before any choice they SHALL be standard and QWERTY. A Dactyl SHALL be drawn as two halves with columns
of different heights and 3 keys for each thumb; 3×6 adds an outer column, 4×6 also a row of digits. The choices SHALL
hold on every page and after a restart, and SHALL change no number of the keyboard.

#### Scenario: Dactyl with Colemak

- **GIVEN** the keyboard is shown
- **WHEN** the user picks Dactyl 3×5 and Colemak
- **THEN** the left half begins with "q w f p g" and the right half with "j l u y"

#### Scenario: Colemak-DH

- **GIVEN** the keyboard is shown in Colemak
- **WHEN** the user picks Colemak-DH
- **THEN** "b" stands in the upper row and "d", "h" and "v" stand in the lower one

#### Scenario: Same keyboard on both pages

- **GIVEN** the user picked Dactyl 3×5 and Colemak on the Statistics page
- **WHEN** the user finishes a test
- **THEN** the report shows the same keyboard and layout

#### Scenario: Keyboard kept after a restart

- **GIVEN** the user picked Dactyl 3×5 and Colemak
- **WHEN** the trainer is started again and Statistics is opened
- **THEN** the keyboard is Dactyl 3×5 in Colemak

#### Scenario: Dvorak

- **GIVEN** the keyboard is shown
- **WHEN** the user picks Dactyl 3×5 and Dvorak
- **THEN** the left half begins with "' , . p y" and the right half with "f g c r l"

### Requirement: Keyboard on the Statistics page

On the Statistics page the keyboard SHALL count the chosen period, and tests or practice, as the tables do. A click on a
letter SHALL show the progress of that letter, and its key SHALL be marked.

#### Scenario: Letter picked on the keyboard

- **GIVEN** the statistics of the month are shown
- **WHEN** the user clicks the key "r"
- **THEN** the numbers and the progress are those of "r" and its key is marked

### Requirement: Keyboard after a test

After a test the keyboard SHALL stand under the weak spots and cover the same tests: all of them, with the share the
weak spots show, or only this test, then with every letter typed in it. A click on a letter SHALL start its lesson
(`lessons`).
Practice by the steps of `mistake-practice` SHALL be excepted.

#### Scenario: Same share as the weak spot

- **GIVEN** "r" is weak and listed with 86 %
- **WHEN** the report for all tests is shown
- **THEN** the key "r" shows 86 %

#### Scenario: Keyboard of this test

- **GIVEN** the user typed "z" 2 times in this test, once wrong
- **WHEN** the user switches the report to this test
- **THEN** the key "z" shows 50 %

#### Scenario: Practice from the keyboard

- **GIVEN** the report after a test is shown
- **WHEN** the user clicks the key "b"
- **THEN** the lesson of "b" starts
