## MODIFIED Requirements

### Requirement: Normal test
The trainer SHALL give a test on random words that lasts 30 seconds, 1, 2, 3, 4 or 5 minutes, or any whole number of seconds from 10 to 300 that the user enters; 1 minute by default. The clock SHALL start with the first typed letter.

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
The typing screen SHALL show the time left and the text, and SHALL tell apart right, wrong, corrected, current and coming letters. It SHALL show the time left in seconds below one minute, and in minutes and seconds from one minute up. It SHALL show no keyboard. It SHALL judge the letter it receives, whatever the keyboard layout.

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
