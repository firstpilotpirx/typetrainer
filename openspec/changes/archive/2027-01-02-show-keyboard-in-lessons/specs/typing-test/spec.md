## MODIFIED Requirements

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

## ADDED Requirements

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
