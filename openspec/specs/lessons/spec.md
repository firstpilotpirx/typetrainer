# lessons Specification

## Purpose

Lead the user through every letter, combination, kind of word, digit and symbol in short lessons, and keep in sight
which of them are passed and which need repeating.

## Requirements

### Requirement: Places of the trainer

The menu SHALL offer one place for each purpose: Test, Courses, Repeat and Statistics. What is typed SHALL be under the
place it was started from; a lesson from the report or the keyboard SHALL be under Courses.

#### Scenario: Places

- **GIVEN** the trainer is open
- **WHEN** the user looks at the menu
- **THEN** it shows Test, Courses, Repeat and Statistics in this order

#### Scenario: Place of a lesson

- **GIVEN** the user opened Courses
- **WHEN** the user starts a lesson
- **THEN** Courses stays the marked place while the lesson is typed and its results are shown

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

### Requirement: Lessons the words allow

A lesson the word list has nothing for SHALL NOT be offered, nor SHALL a part without a lesson.

#### Scenario: Letter in no word

- **GIVEN** the user's own word list holds no word with "q"
- **WHEN** the user opens the course of letters
- **THEN** there is no lesson of "q"

#### Scenario: No long words

- **GIVEN** the user's own word list holds no word of 8 letters or more
- **WHEN** the user opens the course of words
- **THEN** there is no lesson of long words

### Requirement: Lesson of one item

A lesson of a letter, combination, digit or symbol SHALL train it by the steps of `mistake-practice`, from keys to
mixed, with the rules of that capability for the text and for the next step. It SHALL have no time limit but one hour.

#### Scenario: Lesson of a letter

- **GIVEN** the user starts the lesson of "b"
- **WHEN** the first line is shown
- **THEN** it holds groups of "b" and another letter and the step is "Keys"

#### Scenario: Line typed well in a lesson

- **GIVEN** the user typed the first line of the lesson of "th" with 97 % right
- **WHEN** the next line is made
- **THEN** it is of the step "N-grams" of "th"

### Requirement: End of a lesson

A lesson SHALL end by itself when every item in it has passed its last step, and its results SHALL be shown. The user
SHALL be able to stop it before.

#### Scenario: Last step passed

- **GIVEN** the user types a line of the step "Mixed" in the lesson of "b"
- **WHEN** the line ends with 97 % right
- **THEN** the lesson ends and its results show "b" as passed

#### Scenario: Stopped lesson

- **GIVEN** the user is at the step "Words" of the lesson of "b"
- **WHEN** the user stops the lesson
- **THEN** its results show "b" as stopped at "Words"
- **AND** the lesson is not passed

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

### Requirement: Lessons of words

The course of words SHALL have a lesson of short words (up to 4 letters), of medium (5 to 7) and of long ones (8 and
more). Each SHALL take 6 random words of that length, new ones every time, which take turns with lines of the step
"Mixed" made of words of that length.

#### Scenario: Long words

- **GIVEN** the user starts the lesson of long words
- **WHEN** its lines are made
- **THEN** every word has 8 letters or more
- **AND** every third word of a line is the trained one

### Requirement: Several lessons together

The user SHALL be able to pick several single items of a course and type their lessons together: the items take turns
from keys to mixed. Every item that passes SHALL pass its lesson.

#### Scenario: Two letters together

- **GIVEN** the user picked the lessons of "r" and "b"
- **WHEN** they are started
- **THEN** the first line trains one of them, the second line the other, both at the step "Keys"

#### Scenario: One of two passed

- **GIVEN** the user types the lessons of "r" and "b" together and "r" has passed
- **WHEN** the user stops
- **THEN** the lesson of "r" is passed and the lesson of "b" is not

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

### Requirement: State of a lesson

Each lesson SHALL show whether it is new, how far it came when it was begun and not passed, whether it is passed, or
whether it needs repeating: it is passed and its item is weak by mistakes now, by the rules of `weak-spots`. A mix and
a lesson of words SHALL only be new or passed.

#### Scenario: Begun lesson

- **GIVEN** the user stopped the lesson of "a" at the step "Words" and never passed it
- **WHEN** the user opens Courses
- **THEN** the lesson of "a" shows step 3 of 4

#### Scenario: Passed lesson goes wrong again

- **GIVEN** the lesson of "d" is passed and "d" is weak by mistakes now
- **WHEN** the user opens Courses
- **THEN** the lesson of "d" is marked to repeat
- **AND** it still counts as passed

### Requirement: Next lesson

Each course SHALL offer its first lesson that is not passed, in the order shown, with one button, while any other lesson
can be started as well. When all are passed, the first one to repeat SHALL be offered, and without one no lesson.

#### Scenario: Continue

- **GIVEN** the user passed the lessons of "f" and "j", the first two of the letters
- **WHEN** the user opens the course of letters
- **THEN** the third lesson is offered as the next one

#### Scenario: Any lesson is open

- **GIVEN** the user passed no lesson
- **WHEN** the user starts the lesson of "z"
- **THEN** the lesson of "z" is shown

#### Scenario: All passed

- **GIVEN** every lesson of numbers is passed and "7" is to be repeated
- **WHEN** the user opens the course of numbers
- **THEN** the lesson of "7" is offered

### Requirement: Capital letters in lessons

The courses of letters, combinations and words SHALL have a switch for capital letters, off at first and kept while the
page is open. With it on, about every third word of the steps "Words" and "Mixed" SHALL begin with a capital letter.

#### Scenario: Capitals on

- **GIVEN** the user turned capital letters on
- **WHEN** a line of the step "Words" of the lesson of "b" is made
- **THEN** some of its words begin with a capital letter and the others hold none

#### Scenario: No capitals in keys

- **GIVEN** the user turned capital letters on
- **WHEN** the first line of the lesson of "b" is made
- **THEN** it holds small letters only

#### Scenario: No switch for numbers

- **GIVEN** the user opens Courses
- **WHEN** the user chooses numbers or symbols
- **THEN** no switch for capital letters is shown

### Requirement: Screen of a lesson

A lesson SHALL look like practice by steps, but SHALL show the time that has passed instead of the time left and no
choice of a length.

#### Scenario: Time of a lesson

- **GIVEN** the user is typing a lesson
- **WHEN** 70 seconds have passed since the first letter
- **THEN** the screen shows 1:10

#### Scenario: No length

- **GIVEN** a lesson is shown and nothing is typed
- **WHEN** the user looks at the screen
- **THEN** no length can be chosen

### Requirement: Results of a lesson

The results of a lesson SHALL show its speed, accuracy and consistency, each item with a finished line as
`mistake-practice` says, and the ways on: the next lesson, the same one again, and back to the courses.

#### Scenario: Next lesson from the results

- **GIVEN** the user passed the lesson of "f" and the next one not passed is "j"
- **WHEN** the results are shown
- **THEN** the lesson of "j" can be started from them

#### Scenario: Again

- **GIVEN** the results of the lesson of "b" are shown
- **WHEN** the user asks for it again
- **THEN** the lesson of "b" is shown from its first step

#### Scenario: Back to the courses

- **GIVEN** the results of a lesson of combinations are shown
- **WHEN** the user opens Courses
- **THEN** the course of combinations is shown with the new state of the lesson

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
