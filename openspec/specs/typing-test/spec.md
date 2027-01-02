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

The typing screen SHALL show the time left, or in a lesson the time passed, and the text, and SHALL tell apart right,
wrong, corrected, current and coming letters. It SHALL show that time in seconds below one minute, and in minutes and
seconds from one minute up. It SHALL show no keyboard. It SHALL judge the letter it receives, whatever the keyboard
layout.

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

### Requirement: Enter at the end of a line

The typing screen SHALL have a switch for Enter at the end of a line, off by default, for tests and practice. With it
on, the last place of each line SHALL show an Enter sign and need Enter; the places between words inside a line SHALL
still need a space. Enter SHALL count in the results like the space it stands for.

#### Scenario: Enter moves to the next line

- **GIVEN** Enter at the end of a line is on and the user typed the last word of a line
- **WHEN** the user presses Enter
- **THEN** the Enter sign is shown as right and the first letter of the next line is the current one

#### Scenario: Space instead of Enter

- **GIVEN** Enter at the end of a line is on and the user typed the last word of a line
- **WHEN** the user presses the space bar
- **THEN** the Enter sign is shown as wrong

#### Scenario: Enter inside a line

- **GIVEN** Enter at the end of a line is on and the next letter stands inside a line
- **WHEN** the user presses Enter
- **THEN** that letter is shown as wrong

#### Scenario: Switch is off

- **GIVEN** Enter at the end of a line is off and the user typed the last word of a line
- **WHEN** the user presses the space bar
- **THEN** the first letter of the next line is the current one and no Enter sign is shown

#### Scenario: Results with Enter

- **GIVEN** Enter at the end of a line is on
- **WHEN** the user types two lines without a mistake and the test ends
- **THEN** the accuracy is 100 % and the speed counts Enter like a space

### Requirement: The way a line ends is kept

The switch SHALL be shown only while nothing is typed; changing it SHALL keep the text and its waiting clock. The
trainer SHALL keep the choice for later tests, also after it was started again.

#### Scenario: Switching before typing

- **GIVEN** a new test is shown
- **WHEN** the user turns Enter at the end of a line on
- **THEN** the same words are shown with an Enter sign at the end of each line and the clock waits

#### Scenario: Hidden while typing

- **GIVEN** a new test is shown
- **WHEN** the user types the first letter
- **THEN** the switch is not shown any more

#### Scenario: Kept after a restart

- **GIVEN** the user turned Enter at the end of a line on
- **WHEN** the trainer is started again and the page is opened
- **THEN** Enter at the end of a line is still on

### Requirement: Wrong letters in sight

While a wrong letter stands in the text, the typing screen SHALL show the typed letter below the expected one, in tests
and in practice. The expected letter SHALL stay readable and the text SHALL NOT move. A typed space or Enter SHALL be
shown as a sign.

#### Scenario: Wrong letter below the expected one

- **GIVEN** the text begins with "their"
- **WHEN** the user types "thri"
- **THEN** "r" is shown below the expected "e"
- **AND** the text stands where it stood before

#### Scenario: Several wrong letters in a row

- **GIVEN** the text begins with "their"
- **WHEN** the user types "tjwi"
- **THEN** "j" is shown below "h" and "w" below "e"

#### Scenario: Removed mistake

- **GIVEN** a wrong letter is shown below the expected one
- **WHEN** the user removes it with Backspace
- **THEN** no letter is shown there any more

#### Scenario: Another wrong letter at the same place

- **GIVEN** the user typed "r" instead of "e" and removed it
- **WHEN** the user types "w" there
- **THEN** only "w" is shown below the expected "e"

#### Scenario: Wrong space

- **GIVEN** the next letter stands inside a word
- **WHEN** the user presses the space bar
- **THEN** a sign of a space is shown below that letter

#### Scenario: Wrong Enter

- **GIVEN** Enter at the end of a line is on and the next letter stands inside a line
- **WHEN** the user presses Enter
- **THEN** a sign of Enter is shown below that letter

#### Scenario: Wrong letter in practice

- **GIVEN** the user types in practice
- **WHEN** the user types a wrong letter
- **THEN** that letter is shown below the expected one

### Requirement: Place to type in sight

The typing screen SHALL mark the one place to type next, in tests and in practice, by a solid block behind the whole
letter. A space and the sign of Enter SHALL be marked the same way. The letter on the block SHALL stay readable and the
text SHALL NOT move when the block does.

#### Scenario: Next letter on the block

- **GIVEN** the text begins with "their"
- **WHEN** the user types "th"
- **THEN** "e" stands on the block and no other letter does
- **AND** the text stands where it stood before

#### Scenario: Next place is a space

- **GIVEN** the next place of the text is a space
- **WHEN** the user looks at the text
- **THEN** the block fills the place of the space

#### Scenario: Next place is Enter

- **GIVEN** Enter at the end of a line is on
- **WHEN** the user types the last letter of a line
- **THEN** the sign of Enter stands on the block

#### Scenario: Block after a wrong letter

- **GIVEN** the text begins with "their"
- **WHEN** the user types "thx"
- **THEN** "i" stands on the block beside the wrong letter
