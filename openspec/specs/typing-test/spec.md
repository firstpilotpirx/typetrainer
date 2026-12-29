# typing-test Specification

## Purpose

Give the user a timed typing test run from the keyboard, show each letter as right, wrong or corrected, and show
speed, accuracy and consistency at the end.

## Requirements

### Requirement: Normal test

The trainer SHALL give a test on random words that lasts 30 seconds, 1, 2, 3, 4 or 5 minutes, or any whole number of
seconds from 10 to 300 that the user enters; 1 minute by default. The clock SHALL start with the first typed letter.

#### Scenario: Clock waits for the first letter

- **GIVEN** a new test is shown
- **WHEN** the user types nothing
- **THEN** the full time stays on the screen

#### Scenario: Time is over

- **GIVEN** the user is typing a test of 60 seconds
- **WHEN** 60 seconds have passed since the first letter
- **THEN** the test ends and its results are shown

#### Scenario: Longer test

- **GIVEN** a new test is shown
- **WHEN** the user chooses 5 minutes
- **THEN** the test lasts 300 seconds from its first letter

#### Scenario: Own length

- **GIVEN** a new test is shown
- **WHEN** the user enters a length of 90 seconds
- **THEN** a new test is shown that lasts 90 seconds from its first letter

#### Scenario: Wrong own length

- **GIVEN** the user is entering a length
- **WHEN** the user confirms 5 seconds
- **THEN** the allowed lengths are named
- **AND** the test keeps its length

#### Scenario: Entering a length is not typing

- **GIVEN** a new test is shown
- **WHEN** the user enters a length
- **THEN** the clock of the test waits
- **AND** the journal does not grow

### Requirement: Typing screen

The typing screen SHALL show the time left and the text, and SHALL tell apart right, wrong, corrected, current and
coming letters. It SHALL show the time left in seconds below one minute, and in minutes and seconds from one minute
up. It SHALL show no keyboard. It SHALL judge the letter it receives, whatever the keyboard layout.

#### Scenario: Right and wrong letters

- **GIVEN** the text begins with "their"
- **WHEN** the user types "thri"
- **THEN** "t", "h" and "i" are shown as right and "e" as wrong
- **AND** "r" is the current letter

#### Scenario: Corrected letter

- **GIVEN** the user typed a wrong letter
- **WHEN** the user removes it with Backspace and types the right one
- **THEN** the letter is shown as corrected

#### Scenario: Time left in a long test

- **GIVEN** the user is typing a test of 90 seconds
- **WHEN** 20 seconds have passed since the first letter
- **THEN** the time left is shown as 1:10

### Requirement: Keyboard control

The user SHALL be able to run tests without the mouse.

#### Scenario: New text

- **GIVEN** a test or its results are shown
- **WHEN** the user presses Tab
- **THEN** a new test with other words is shown and its clock waits

#### Scenario: Early finish

- **GIVEN** the user is typing a test
- **WHEN** the user presses Escape
- **THEN** the test ends and its results cover the time typed

#### Scenario: Escape before typing

- **GIVEN** a new test is shown and nothing is typed
- **WHEN** the user presses Escape
- **THEN** the same test stays on the screen

### Requirement: Basic results

After a test the trainer SHALL show its speed, accuracy, consistency and its speed during the test. Speed SHALL be the
letters right at the end, spaces included, in words of 5 letters per minute. Accuracy SHALL be the share of right
letter presses among all letter presses. Consistency SHALL be 100 % for an even speed and fall as the speed per second
spreads, never below 0 %.

#### Scenario: Speed

- **GIVEN** a test of 60 seconds
- **WHEN** the user ends it with 200 right letters and 5 wrong ones in the text
- **THEN** the speed is 40 words per minute

#### Scenario: A corrected mistake counts

- **GIVEN** the user pressed 9 right letters and 1 wrong one
- **WHEN** the user corrects the wrong one with 1 right press and the test ends
- **THEN** the accuracy is 10 of 11 presses, 91 %

#### Scenario: Even speed

- **GIVEN** the user typed the same number of letters in every second
- **WHEN** the test ends
- **THEN** the consistency is 100 %

#### Scenario: Results are the same after a restart

- **GIVEN** a finished test with its results shown
- **WHEN** the trainer is started again and the results of that test are asked for
- **THEN** the results are the same
