## ADDED Requirements

### Requirement: Layout of the letters

The course of letters SHALL show a choice of the layout: QWERTY, Colemak, Colemak-DH or Dvorak; the other courses SHALL
show none. It SHALL be the choice of `keyboard-map`, kept as there. Picking a layout SHALL show its rows at once, each
from the index finger outwards, and its own count of passed lessons. Each of the 26 letters SHALL have one lesson in
every layout.

#### Scenario: Colemak picked

- **GIVEN** the course of letters is open in QWERTY
- **WHEN** the user picks Colemak
- **THEN** the home row holds "t n s e r i a o d h" in some order and begins with "t" and "n"
- **AND** the top row holds "q w f p g j l u y" and the bottom row "z x c v b k m"

#### Scenario: Colemak-DH picked

- **GIVEN** the course of letters is open
- **WHEN** the user picks Colemak-DH
- **THEN** the home row holds "a r s t g m n e i o"

#### Scenario: Dvorak picked

- **GIVEN** the course of letters is open
- **WHEN** the user picks Dvorak
- **THEN** the home row holds "a o e u i d h t n s"
- **AND** the top row holds "p y f g c r l" and the bottom row "q j k x b m w v z"

#### Scenario: Hands of Dvorak

- **GIVEN** the layout is Dvorak
- **WHEN** the user starts the mix of the left hand
- **THEN** it trains the letters "p y a o e u i q j k x" only

#### Scenario: Same layout on the keyboard

- **GIVEN** the user picked Dvorak in the course of letters
- **WHEN** the user opens Statistics, also after a restart
- **THEN** the keyboard is shown in Dvorak

#### Scenario: No layout for other courses

- **GIVEN** the user opens Courses
- **WHEN** the user chooses N-grams, words, numbers or symbols
- **THEN** no choice of a layout is shown

#### Scenario: Several picked before the layout changes

- **GIVEN** the user picked the lessons of "r" and "b" together
- **WHEN** the user picks another layout
- **THEN** both stay picked and are started in the new layout

## MODIFIED Requirements

### Requirement: Courses

The trainer SHALL offer the courses letters, combinations, words, numbers and symbols, each in parts: letters by the
home, top and bottom row of the chosen layout and together; combinations by 2, 3, 4 and 5 letters. Each course SHALL
show how many of its lessons are passed.

#### Scenario: Course of letters

- **GIVEN** the layout is QWERTY and the user opens Courses
- **WHEN** the user chooses letters
- **THEN** the parts are the home row, the top row, the bottom row and all rows together
- **AND** each of the 26 letters has one lesson

#### Scenario: Course of combinations

- **GIVEN** the user opens Courses
- **WHEN** the user chooses combinations
- **THEN** the 48 most frequent combinations of 2, of 3, of 4 and of 5 letters have a lesson each

#### Scenario: Passed lessons of a course

- **GIVEN** the user passed 2 lessons of letters
- **WHEN** the user opens Courses
- **THEN** the course of letters shows 2 passed lessons of all it has

### Requirement: Mixes

A part with at least 2 lessons SHALL have a mix of all its items; letters and numbers SHALL have one of each hand, and
letters, numbers and symbols one of all. In a mix the items SHALL take turns from the step "Mixed" on; the rows
and the hands of letters SHALL be those of the chosen layout. The words SHALL be those of the part, for a row or a hand
of its letters only as far as the list has such words. A mix SHALL be passed when every item passed in one go. The
lessons of words SHALL have no mix.

#### Scenario: Mix of the home row

- **GIVEN** the layout is QWERTY and the user starts the mix of the home row
- **WHEN** the lines are made
- **THEN** each line trains another letter of the home row at the step "Mixed"
- **AND** the words hold letters of the home row only, where the list has such words

#### Scenario: Mix passed

- **GIVEN** the user typed a line of every letter of the home row but "a" well in its mix
- **WHEN** the line of "a" ends with 97 % right
- **THEN** the mix ends and is passed
- **AND** the lessons of the single letters stay as they were

#### Scenario: Mix of the home row of Colemak

- **GIVEN** the layout is Colemak and the user starts the mix of the home row
- **WHEN** the lines are made
- **THEN** each line trains another one of the letters "a r s t d h n e i o"

### Requirement: What is passed

A lesson SHALL be passed once its item went through all steps in a finished practice by steps, in a lesson, in Repeat
or from the report alike, also in one typed before this version. It SHALL stay passed, also after a restart. A
letter, and a mix of letters, SHALL be passed and begun only in the layout chosen when it was typed; one typed before
layouts were kept with it SHALL count for QWERTY. All other lessons SHALL be the same in every layout.

#### Scenario: Passed after a restart

- **GIVEN** the user passed the lesson of "b"
- **WHEN** the trainer is started again and Courses is opened
- **THEN** the lesson of "b" is passed

#### Scenario: Passed in Repeat

- **GIVEN** "b" passed all steps in Repeat
- **WHEN** the user opens Courses
- **THEN** the lesson of "b" is passed

#### Scenario: Passed lesson typed again badly

- **GIVEN** the lesson of "b" is passed
- **WHEN** the user types it again and stops at "Keys"
- **THEN** the lesson of "b" is still passed

#### Scenario: Passed in one layout

- **GIVEN** the user passed the lesson of "t" in QWERTY
- **WHEN** the user picks Colemak in the course of letters
- **THEN** the lesson of "t" is new
- **AND** it is passed again once QWERTY is picked

#### Scenario: Letter typed before layouts were kept

- **GIVEN** the journal of an older version holds a passed lesson of "f"
- **WHEN** the user opens the course of letters
- **THEN** the lesson of "f" is passed in QWERTY and new in Dvorak

#### Scenario: Combination in another layout

- **GIVEN** the user passed the lesson of "th" in QWERTY
- **WHEN** the user picks Dvorak and opens the course of combinations
- **THEN** the lesson of "th" is passed
