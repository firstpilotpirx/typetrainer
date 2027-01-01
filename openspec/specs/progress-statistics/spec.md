# progress-statistics Specification

## Purpose

Show how speed, accuracy and consistency change over time, for the whole typing and for every letter, combination and
word, so that the user sees whether practice helps and what is still weak.

## Requirements

### Requirement: Statistics page

The trainer SHALL have a Statistics page that opens from the menu at any time. It SHALL count the finished tests of the
chosen period when it is opened and on each change of the choice.

#### Scenario: Opened without a test before

- **GIVEN** the user typed tests on earlier days and the page was just loaded
- **WHEN** the user opens Statistics
- **THEN** the numbers, the progress and the three tables of the last month are shown

#### Scenario: A new test counts at once

- **GIVEN** the user looked at the statistics of the day
- **WHEN** the user finishes another test and opens Statistics again
- **THEN** the new test is counted

#### Scenario: No tests in the period

- **GIVEN** the user typed nothing today
- **WHEN** the user chooses the day
- **THEN** the page says that there are no tests in this period

#### Scenario: Statistics cannot be loaded

- **GIVEN** the trainer cannot read its journal
- **WHEN** the user opens Statistics
- **THEN** the page says that the statistics could not be loaded

### Requirement: Periods

The user SHALL choose a day (today), a week (the last 7 days), a month (the last 30 days), a year (this month and the 11
before it) or all time. A test SHALL belong to the day its first letter had on the user's calendar.

#### Scenario: Last 7 days

- **GIVEN** tests were typed today, 6 days ago and 7 days ago
- **WHEN** the user chooses the week
- **THEN** the tests of today and of 6 days ago are counted and the third is not

#### Scenario: Test before midnight

- **GIVEN** a test began at 23:59 yesterday and ended today
- **WHEN** the user chooses the day
- **THEN** that test is not counted

### Requirement: Tests and practice apart

Statistics of the typing and the list of tests SHALL count normal tests only, or on a switch practice only, never both
together, and SHALL show how many were counted. Only the view of the weak spots SHALL count both together, as
`weak-progress` says. An unfinished test SHALL NOT count.

#### Scenario: Practice does not lower the tests

- **GIVEN** the user typed tests at 40 words per minute and practice at 20
- **WHEN** the statistics of tests are shown
- **THEN** the speed is 40

#### Scenario: Practice alone

- **GIVEN** the user typed 3 tests and 2 practices today
- **WHEN** the user switches to practice
- **THEN** 2 are counted, with their own speed

### Requirement: Numbers of a period

The speed, accuracy and consistency of a period SHALL be the averages of its tests, each test weighted by its counted
time. Each SHALL show its difference to the period of the same length before it, when that one has tests.

#### Scenario: Long and short test

- **GIVEN** a test of 1 minute at 60 words per minute and one of 3 minutes at 40
- **WHEN** the statistics of the day are shown
- **THEN** the speed is 45

#### Scenario: Better than before

- **GIVEN** the speed was 43 in the 30 days before and is 47 in the last 30 days
- **WHEN** the user chooses the month
- **THEN** the speed shows 47 and a rise of 4

#### Scenario: Nothing before

- **GIVEN** the user began to type this week
- **WHEN** the user chooses the week
- **THEN** no difference is shown

### Requirement: Progress

The page SHALL draw the chosen one of speed, accuracy and consistency over the period: a point for each test of the
day, each day of the week, each 2 days of the month and each month of the year; over all time for each day, week, month,
quarter or year, the shortest of which at most 15 lie between the first and the last test, or each year when even
these are more. Where nothing was typed there SHALL be no point.

#### Scenario: Another number is chosen

- **GIVEN** the progress of the speed is shown
- **WHEN** the user picks the accuracy
- **THEN** the progress of the accuracy is shown for the same period

#### Scenario: Day without a test

- **GIVEN** the user typed on Monday and Wednesday only
- **WHEN** the user chooses the week
- **THEN** the progress has a point for each of these two days and none between them

#### Scenario: All time of a new user

- **GIVEN** the user has typed for 10 days
- **WHEN** the user chooses all time
- **THEN** the progress has a point for each day

### Requirement: Tables of letters, combinations and words

The page SHALL list the letters, combinations of 2 to 5 letters and words of the period in three tables, each with its
share of right ones in percent and its speed, counted by the rules of the weak spots. One with fewer samples in the
period than a weak spot needs SHALL be left out. The smallest share SHALL come first.

#### Scenario: Known accuracy and speed

- **GIVEN** in the period "r" was right in 88 of 100 cases and took 300 milliseconds on average
- **WHEN** the tables are shown
- **THEN** "r" has 88 % and 40 words per minute

#### Scenario: Too few samples in the period

- **GIVEN** the user typed "q" 3 times in the period
- **WHEN** the tables are shown
- **THEN** "q" is not among the letters

#### Scenario: Nothing with enough samples

- **GIVEN** no word was typed twice in the period
- **WHEN** the tables are shown
- **THEN** the table of words says that there are too few samples

### Requirement: Rows of a table

The user SHALL be able to sort a table by every column and to show combinations of one length only. Each table SHALL
show its first rows and, when asked, up to 200, and SHALL say how many there are; sorting SHALL cover all of them.

#### Scenario: Sorted by speed

- **GIVEN** the letters are listed, only the first ones shown
- **WHEN** the user sorts them by speed
- **THEN** the slowest of all letters come first

#### Scenario: Combinations of three letters

- **GIVEN** combinations of every length are listed
- **WHEN** the user picks the length 3
- **THEN** only combinations of 3 letters are listed

#### Scenario: More rows than fit

- **GIVEN** 300 combinations are listed, only the first ones shown
- **WHEN** the user asks for all
- **THEN** the first 200 are shown and the page says that there are 300

### Requirement: Progress of one spot

A click on a letter, combination or word SHALL show its own accuracy, speed and consistency and its progress over the
period, until the user goes back to the whole typing. The consistency of a spot SHALL tell how even its times are,
counted like that of a test.

#### Scenario: One combination

- **GIVEN** the statistics of the month are shown
- **WHEN** the user picks "th"
- **THEN** the numbers and the progress are those of "th"

#### Scenario: Back to the whole typing

- **GIVEN** the progress of "th" is shown
- **WHEN** the user goes back
- **THEN** the numbers and the progress of all tests of the period are shown

#### Scenario: Spot not typed in another period

- **GIVEN** the progress of "th" is shown and today's tests do not hold "th"
- **WHEN** the user chooses the day
- **THEN** the page says that there is nothing about "th" in this period

### Requirement: Views of the page

The Statistics page SHALL have three views: the typing as a whole, the weak spots and the tests. It SHALL open with the
typing. The chosen period SHALL stay when the view changes. The choice between tests and practice SHALL be offered where
they are counted apart: for the typing and the list of tests.

#### Scenario: Period stays

- **GIVEN** the user chose the week in the view of the typing
- **WHEN** the user opens the weak spots
- **THEN** the weak spots of the week are shown

#### Scenario: No choice of practice for the weak spots

- **GIVEN** the Statistics page is open
- **WHEN** the user opens the weak spots
- **THEN** there is no choice between tests and practice

### Requirement: Sorted lists of the views

The user SHALL be able to sort the weak spots, the tests and the mistakes of a test by every column.

#### Scenario: Tests with the most mistakes

- **GIVEN** the tests of the month are listed
- **WHEN** the user sorts them by mistakes, the most first
- **THEN** the test with the most mistakes of all listed comes first
