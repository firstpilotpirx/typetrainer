## MODIFIED Requirements

### Requirement: Keyboards and layouts

The user SHALL choose the keyboard: standard, Dactyl 3×5, Dactyl 3×6 or Dactyl 4×6, and the layout: QWERTY, Colemak,
Colemak-DH or Dvorak. Before any choice they SHALL be standard and QWERTY. A Dactyl SHALL be drawn as two halves with columns
of different heights and 3 keys for each thumb; 3×6 adds an outer column, 4×6 also a row of digits. The choices SHALL
hold on every page and after a restart, and SHALL change no number of the keyboard.

#### Scenario: Dactyl with Colemak

- **GIVEN** the keyboard is shown
- **WHEN** the user picks Dactyl 3×5 and Colemak
- **THEN** the left half begins with "q w f p g" and the right half with "j l u y"

#### Scenario: Colemak-DH

- **GIVEN** the keyboard is shown in Colemak
- **WHEN** the user picks Colemak-DH
- **THEN** "b" stands in the upper row and "d", "h" and "v" stand in the lower one

#### Scenario: Same keyboard on both pages

- **GIVEN** the user picked Dactyl 3×5 and Colemak on the Statistics page
- **WHEN** the user finishes a test
- **THEN** the report shows the same keyboard and layout

#### Scenario: Keyboard kept after a restart

- **GIVEN** the user picked Dactyl 3×5 and Colemak
- **WHEN** the trainer is started again and Statistics is opened
- **THEN** the keyboard is Dactyl 3×5 in Colemak

#### Scenario: Dvorak

- **GIVEN** the keyboard is shown
- **WHEN** the user picks Dactyl 3×5 and Dvorak
- **THEN** the left half begins with "' , . p y" and the right half with "f g c r l"
