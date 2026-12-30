## ADDED Requirements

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
