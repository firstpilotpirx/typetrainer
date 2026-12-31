# weak-spots Specification

## Purpose

Find the letters, letter combinations, words, numbers and symbols the user mistypes or types slowly, and show them after
a test, so that the user knows what to practise.

## Requirements

### Requirement: What is counted

The trainer SHALL count letters, combinations of 2 to 5 letters inside a word, words of the word list, digits and
symbols, in every finished test and practice. A capital letter SHALL count as its small one. A combination or a word is
right when all of its letters are. A mistake SHALL count even when it was corrected.

#### Scenario: Corrected mistake

- **GIVEN** the user typed "r" 10 times, once wrong at first and then corrected
- **WHEN** the test ends
- **THEN** "r" is right in 9 of 10 cases, 90 %

#### Scenario: Combination with one wrong letter

- **GIVEN** the user typed "th" 5 times, once with a wrong "h"
- **WHEN** the test ends
- **THEN** "th" is right in 4 of 5 cases, 80 %

#### Scenario: Unfinished test

- **GIVEN** the user closed the page during a test with mistakes
- **WHEN** the weak spots are counted
- **THEN** that test changes nothing

### Requirement: One slip is one mistake

When several wrong letters follow each other, only the first SHALL be a mistake; the others, until a right letter or a
correction, SHALL count neither as right nor as wrong.

#### Scenario: Skipped letter

- **GIVEN** the text holds "their"
- **WHEN** the user leaves out "h" and types on until the end of the word
- **THEN** only "h" counts as a mistake

### Requirement: Time of a spot

The time of a letter SHALL be the time since the letter before it, both typed right at the first try; the time of a
combination or a word SHALL be the average of its letters after the first. A pause of more than 2 seconds SHALL NOT
count, nor the first letter of a word, which holds the reading of the word; for digits and symbols the first SHALL
count.

#### Scenario: Long pause

- **GIVEN** the user typed "b" 300 milliseconds after the letter before it, each time but one
- **WHEN** that one time the user waited 5 seconds
- **THEN** the time of "b" is 300 milliseconds

### Requirement: Enough samples

Over all tests a letter SHALL be judged from 10 samples on, a combination, a digit or a symbol from 5 and a word from 2.
Where nothing of a kind has enough samples, the report SHALL say that more tests are needed.

#### Scenario: Too few samples in the report

- **GIVEN** the user has typed one short test
- **WHEN** its report is shown for all tests
- **THEN** a kind without enough samples says that more tests are needed

### Requirement: Weak spots

Over all tests a spot SHALL be weak by mistakes when less than 95 % of its samples are right, over all of them or over
those of the last 3 days it was typed, each with enough samples; the smaller share SHALL be shown. It SHALL be weak by
slowness when its time is at least one and a half times the average time of the judged spots of its kind; digits and
symbols are one kind. Weak spots by mistakes SHALL come first, the smallest
share of right ones first, then those by slowness, the slowest first.

#### Scenario: Known weak spots

- **GIVEN** a journal in which "r" is right in 80 %, "b" in 90 % and every other letter in 99 % of many samples
- **WHEN** the report for all tests is shown
- **THEN** the weak letters are "r" and "b", in that order

#### Scenario: New mistakes in a well known letter

- **GIVEN** "n" was right in 99 % of many samples, and in half of its samples of the last 3 days
- **WHEN** the report for all tests is shown
- **THEN** "n" is among the weak letters with the share of the last 3 days

#### Scenario: Slow letter

- **GIVEN** the user types "p" right but takes twice the average time for it
- **WHEN** the report for all tests is shown
- **THEN** "p" stands after the letters that are weak by mistakes

### Requirement: Learned spot

A spot weak by mistakes SHALL stop being weak by mistakes when, on the last 3 days it was typed, it has enough samples
and at least 98 % of them are right. New mistakes SHALL bring it back.

#### Scenario: Learned letter

- **GIVEN** "r" was weak, and on the last 3 days the user typed it many times without a mistake
- **WHEN** the weak letters are shown
- **THEN** "r" is not among them and the next weak letter takes its place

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

### Requirement: Report of one test

The report SHALL cover all tests, and on a switch only this test: then it lists what was mistyped in it, however few the
samples, the most mistakes first.

#### Scenario: Only this test

- **GIVEN** the report for all tests is shown
- **WHEN** the user switches to this test
- **THEN** only what was mistyped in this test is listed

### Requirement: No doubled combinations

A combination that holds, or is part of, one listed before it SHALL be left out of the report. Of equally weak ones the
shorter SHALL come first, then the alphabet decides.

#### Scenario: Overlapping combinations

- **GIVEN** "th" and "the" are weak and "th" is worse
- **WHEN** the report is shown
- **THEN** "th" is listed and "the" is not

### Requirement: Mixed up letters

The report SHALL show up to 4 pairs of an expected and a typed letter with how many times they were mixed up, the most
frequent first; over all tests only pairs that came at least twice. A capital letter SHALL be shown as a capital here.

#### Scenario: Mixed up pair

- **GIVEN** the user typed "i" for "e" 6 times and "s" for "r" 4 times
- **WHEN** the report is shown
- **THEN** it shows "e" typed as "i" 6 times, then "r" typed as "s" 4 times
