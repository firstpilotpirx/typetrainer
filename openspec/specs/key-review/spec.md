# key-review Specification

## Purpose

Show what the user really typed in a finished test: which letters were right, corrected or left wrong, each mistake with
its erased letters, and what the corrections cost, for one test and for a period.

## Requirements

### Requirement: Review of a test

The trainer SHALL show for every finished test or practice its typed text with every place marked as right, corrected (it
held a wrong letter and is right at the end) or left wrong. The text SHALL end where the user stopped.

#### Scenario: Three kinds of places

- **GIVEN** the user typed "the house", corrected a wrong "h" in "the" and left a wrong "u" in "house"
- **WHEN** the review of that test is opened
- **THEN** "h" in "the" is marked as corrected, "u" in "house" as left wrong and every other letter as right

#### Scenario: Test of an older version

- **GIVEN** the journal holds a test typed before the trainer had a review
- **WHEN** the user opens its review
- **THEN** its text and its mistakes are shown like those of a new test

#### Scenario: Practice whose text grew

- **GIVEN** the user typed four lines of practice of mistakes
- **WHEN** the user opens its review
- **THEN** the text of all four lines is shown

### Requirement: List of mistakes

The review SHALL list the mistakes of the test in the order typed, each with its word, the expected and the typed
letters, the erased letters, and whether it was corrected. Several wrong letters in a row SHALL be one mistake. A mistake
that is not right at the end, also an erased one, SHALL be left wrong.

#### Scenario: Corrected mistake

- **GIVEN** the user typed "through" with "p" for "o", erased the "p" and typed "ough"
- **WHEN** the review is opened
- **THEN** the list shows "through" with "o" typed as "p", one erased letter, and that it was corrected

#### Scenario: Right letters erased too

- **GIVEN** the user typed a wrong letter and two right ones after it, then erased all three and typed them again
- **WHEN** the review is opened
- **THEN** the list shows one mistake with three erased letters

#### Scenario: Skipped letter

- **GIVEN** the user left out a letter, so that the four letters after it were wrong, and did not go back
- **WHEN** the review is opened
- **THEN** the list shows one mistake of that word, left wrong

#### Scenario: Erased and not typed again

- **GIVEN** the time was over when the user had erased a wrong letter and not typed the right one
- **WHEN** the review is opened
- **THEN** the list shows that mistake as left wrong

#### Scenario: No mistakes

- **GIVEN** the user typed a test without a mistake
- **WHEN** the review is opened
- **THEN** it says that there were no mistakes

### Requirement: Numbers of correction

The trainer SHALL count for a test and for a period the mistakes, those corrected and those left, the erased letters,
and the time corrections took: from the first wrong letter to the right one in its place. A pause of more than 2
seconds SHALL NOT count in that time.

#### Scenario: Numbers of one test

- **GIVEN** the user made 5 mistakes, corrected 4 of them and erased 7 letters
- **WHEN** the review is opened
- **THEN** it shows 5 mistakes, 4 corrected, 1 left and 7 erased letters

#### Scenario: Right letters erased without a mistake

- **GIVEN** the user made no mistake, but erased two right letters and typed them again
- **WHEN** the review is opened
- **THEN** it shows no mistakes and 2 erased letters

#### Scenario: Numbers of a period

- **GIVEN** the user typed two tests today, one with 5 mistakes and one with 3
- **WHEN** the list of the tests of the day is shown
- **THEN** it shows 8 mistakes over it

#### Scenario: Pause during a correction

- **GIVEN** the user made a mistake, waited 10 seconds and corrected it within 1 second
- **WHEN** the review is opened
- **THEN** the time of the correction is 1 second

### Requirement: List of tests

The Statistics page SHALL list the finished tests of the chosen period, or the practices, the newest first, each with
its time, length, speed, accuracy, mistakes and mistakes left. A click SHALL open the review of that test, from which
the user can go back to the list. At most the newest 200 SHALL be listed, and the page SHALL say how many there are.

#### Scenario: Old test

- **GIVEN** the user typed a test three weeks ago
- **WHEN** the user chooses the month and clicks that test
- **THEN** its review is shown

#### Scenario: Back to the list

- **GIVEN** the review of a test of the month is open
- **WHEN** the user goes back
- **THEN** the tests of the month are listed again

#### Scenario: Unfinished test

- **GIVEN** the user closed the page during a test today
- **WHEN** the tests of the day are listed
- **THEN** that test is not among them

#### Scenario: More tests than fit

- **GIVEN** the user typed 250 tests in the month
- **WHEN** the tests of the month are listed
- **THEN** the newest 200 are listed and the page says that there are 250

### Requirement: Review after a test

The results of a test or practice SHALL lead to its review and the review back to the results.

#### Scenario: From the results

- **GIVEN** the results of a test are shown
- **WHEN** the user opens what was typed
- **THEN** the review of that test is shown, and going back shows the results again

#### Scenario: Review cannot be loaded

- **GIVEN** the trainer cannot read its journal
- **WHEN** the user opens a review
- **THEN** the page says that the test could not be loaded
