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
seconds from one minute up. It SHALL show
a keyboard only while the user has turned it on. It SHALL judge the letter it receives, whatever the keyboard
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

### Requirement: Keyboard below the text

The typing screen SHALL have a switch that shows the keyboard of `keyboard-map` below the text, in the chosen keyboard
and layout and without numbers. It SHALL be off at first, and usable before and while the user types. Lessons and Repeat
SHALL share one choice, tests SHALL have their own; both SHALL hold after a restart.

#### Scenario: Keyboard turned on in a lesson

- **GIVEN** the user chose the Totem with Colemak and a lesson is shown
- **WHEN** the user turns the keyboard on
- **THEN** the Totem with Colemak is shown below the text

#### Scenario: Keyboard off at first

- **GIVEN** the user never turned the keyboard on
- **WHEN** a test or a lesson is shown
- **THEN** there is no keyboard on the screen

#### Scenario: Turned on while typing

- **GIVEN** the user typed some letters of a lesson
- **WHEN** the user turns the keyboard on
- **THEN** the keyboard is shown, the typed letters stay and the clock runs on
- **AND** the next letter typed is judged as before

#### Scenario: One choice for lessons and Repeat

- **GIVEN** the user turned the keyboard on in a lesson
- **WHEN** the user opens Repeat and starts it
- **THEN** the keyboard is shown

#### Scenario: Tests have their own choice

- **GIVEN** the user turned the keyboard on in a lesson and never in a test
- **WHEN** the user opens Test
- **THEN** there is no keyboard on the screen

#### Scenario: Keyboard still on after a restart

- **GIVEN** the user turned the keyboard on in a lesson
- **WHEN** the trainer is started again and a lesson is opened
- **THEN** the keyboard is shown

### Requirement: Choice of the keyboard before typing

While the keyboard is shown and nothing is typed, the typing screen SHALL let the user choose the keyboard and the
layout. They SHALL be the same choices as on the other pages. The text SHALL stay the same, except that a lesson or Repeat
which trains letters SHALL begin anew in the picked layout. The next key pressed after a choice SHALL be typed into the
text.

#### Scenario: Chosen in a lesson

- **GIVEN** the keyboard is shown in a lesson and nothing is typed
- **WHEN** the user picks Corne 3×6
- **THEN** the picture becomes the Corne 3×6 and the text stays the same
- **AND** Statistics shows the Corne 3×6 too

#### Scenario: Layout picked in a mix of letters

- **GIVEN** the mix of the home row is shown in QWERTY and nothing is typed
- **WHEN** the user picks Colemak
- **THEN** a new text trains the home row of Colemak, and the picture is in Colemak
- **AND** what is passed in it counts for Colemak

#### Scenario: Layout picked in a test

- **GIVEN** the keyboard is shown in a test and nothing is typed
- **WHEN** the user picks Colemak
- **THEN** the picture is in Colemak and the text stays the same

#### Scenario: Typing right after a choice

- **GIVEN** the user just picked a keyboard from the list
- **WHEN** the user types the first letter of the text
- **THEN** it is typed into the text and the keyboard stays the picked one

#### Scenario: No choice while typing

- **GIVEN** the keyboard is shown and nothing is typed
- **WHEN** the user types the first letter
- **THEN** the keyboard stays and its choices are gone

### Requirement: Next key on the keyboard

The shown keyboard SHALL mark the key of the next place of the text: the key of a letter or sign, of the space or of
Enter. When it needs Shift, a Shift key SHALL be marked too. When the chosen keyboard has no key for it, the sign SHALL
be named below the picture and no key marked.

#### Scenario: Next letter

- **GIVEN** the keyboard is shown and the text begins with "their"
- **WHEN** the user types "t"
- **THEN** the key "h" is marked as the next one and "t" is not

#### Scenario: Capital letter

- **GIVEN** the keyboard is shown
- **WHEN** the next letter is "B"
- **THEN** the key "b" and a Shift key are marked as the next ones

#### Scenario: Symbol with Shift

- **GIVEN** the standard keyboard is shown with QWERTY
- **WHEN** the next sign is "?"
- **THEN** the key "/" and a Shift key are marked as the next ones

#### Scenario: Space is next

- **GIVEN** the keyboard is shown
- **WHEN** the next place is a space
- **THEN** the key of the space is marked

#### Scenario: Sign without a key

- **GIVEN** the Totem is shown
- **WHEN** the next sign is "7"
- **THEN** no key is marked and the line below the picture says that this keyboard has no key for "7"

### Requirement: Pressed keys on the keyboard

The shown keyboard SHALL mark each pressed key from its press to its release, by the letter that arrived. A wrong one
SHALL look different from a right one, and both different from the next key. When the page is left, no key SHALL stay
marked as pressed.

#### Scenario: Right key held

- **GIVEN** the keyboard is shown and the next letter is "t"
- **WHEN** the user presses "t" and holds it
- **THEN** the key "t" is marked as pressed and right

#### Scenario: Key released

- **GIVEN** the user holds "t"
- **WHEN** the user releases it
- **THEN** the key "t" is no longer marked as pressed

#### Scenario: Wrong key

- **GIVEN** the keyboard is shown and the next letter is "t"
- **WHEN** the user presses "r" and holds it
- **THEN** the key "r" is marked as wrong

#### Scenario: Another layout on the computer

- **GIVEN** Colemak is chosen and the computer types QWERTY
- **WHEN** the user presses the key that gives "s"
- **THEN** the key that stands for "s" in Colemak is marked

#### Scenario: Two keys at once

- **GIVEN** the user holds "t"
- **WHEN** the user presses "h" before releasing "t"
- **THEN** both keys are marked as pressed

#### Scenario: Page left with a key held

- **GIVEN** the user holds "t"
- **WHEN** the user goes to another window
- **THEN** no key is marked as pressed
