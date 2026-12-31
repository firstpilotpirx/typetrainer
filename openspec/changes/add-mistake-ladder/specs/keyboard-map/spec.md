## MODIFIED Requirements

### Requirement: Letters on the keyboard

The Statistics page and the report after a test SHALL show a picture of a keyboard with every letter at its place. A
letter with enough samples SHALL show its share of right ones; one without SHALL stay plain, except in the report of
one test, where every typed letter is shown. While no letter that has a key can be shown, no keyboard SHALL be drawn.
Digits, symbols and the keys of the thumbs SHALL be drawn without numbers. The results of practice by the steps of
`mistake-practice` SHALL show no keyboard.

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

### Requirement: Keyboard after a test

After a test the keyboard SHALL stand under the weak spots and cover the same tests: all of them, with the share the
weak spots show, or only this test, then with every letter typed in it. A click on a letter SHALL start its practice.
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
- **THEN** practice of the letter "b" starts
