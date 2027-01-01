## MODIFIED Requirements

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
