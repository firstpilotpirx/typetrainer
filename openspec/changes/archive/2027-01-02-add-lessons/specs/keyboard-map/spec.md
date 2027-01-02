## MODIFIED Requirements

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
