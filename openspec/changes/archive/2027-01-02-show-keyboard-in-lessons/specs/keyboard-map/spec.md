## MODIFIED Requirements

### Requirement: Letters on the keyboard

The Statistics page and the report after a test, but not after practice by the steps of `mistake-practice`, SHALL show
a keyboard with every letter at its place. A letter with enough samples SHALL show its share of right ones; one without
SHALL stay plain, except in the report of one test, where every typed letter is shown. While no letter with a key can
be shown, no keyboard SHALL be drawn. Digits, symbols and the keys of the thumbs SHALL be drawn without numbers.
Space, Enter and Shift SHALL be named.

#### Scenario: Keyboard of a period

- **GIVEN** the user typed "r" right in 88 % of many cases this month
- **WHEN** the statistics of the month are shown
- **THEN** the key "r" shows 88 %, as the table of letters does

#### Scenario: Letter with too few samples

- **GIVEN** the user typed "q" 3 times in the period and other letters often
- **WHEN** the keyboard is shown
- **THEN** the key "q" is plain, without a number, and a click on it does nothing

#### Scenario: Nothing to show yet

- **GIVEN** no letter has enough samples
- **WHEN** the statistics or the report are shown
- **THEN** there is no keyboard

### Requirement: Keyboards and layouts

The user SHALL choose the keyboard from a list in groups: standard; Dactyl 3×5, 3×6 and 4×6; the other split ones of
`Popular keyboards`; ortholinear. The layout SHALL be QWERTY, Colemak, Colemak-DH or Dvorak. Before any choice they SHALL
be standard and QWERTY. A Dactyl SHALL be drawn as two halves with columns of different heights and 3 keys for each
thumb; 3×6 adds an outer column, 4×6 also a row of digits. The choices SHALL hold on every page and after a restart, and
SHALL change no number of the keyboard.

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

## ADDED Requirements

### Requirement: Popular keyboards

The user SHALL be able to choose the Totem, Corne 3×5, Corne 3×6, Ferris Sweep, Lily58, Sofle, Kyria, ErgoDox,
Moonlander and the ortholinear Planck. Each SHALL be drawn in its own shape, with as many keys as the real one has, in
every layout, and in the style of the others.

#### Scenario: Totem

- **GIVEN** the keyboard is shown in QWERTY
- **WHEN** the user picks the Totem
- **THEN** each half has 3 rows of 5 letters or signs, one more key outside the lowest row and 3 keys for the thumb

#### Scenario: Number of keys

- **GIVEN** the keyboard is shown
- **WHEN** the user picks one of these keyboards
- **THEN** the picture has 38 keys for the Totem, 36 and 42 for the Cornes, 34 for the Ferris Sweep, 58 for the Lily58
- **AND** 58 for the Sofle, 50 for the Kyria, 76 for the ErgoDox, 72 for the Moonlander and 47 for the Planck

#### Scenario: Layout on a new keyboard

- **GIVEN** the Planck is shown
- **WHEN** the user picks Colemak
- **THEN** the upper row holds "q w f p g j l u y"

#### Scenario: Groups of the list

- **GIVEN** the keyboard is shown
- **WHEN** the user opens the list of keyboards
- **THEN** they stand in the groups Standard, Dactyl, Split and Ortholinear

### Requirement: Keys beside the letters

The standard keyboard and every keyboard with a row of digits SHALL show the digits. The standard keyboard SHALL have a
key for every sign of the lessons. Space and Enter SHALL stand under the thumbs of a split keyboard, and Shift in its
outer columns, or under a thumb when it has none.

#### Scenario: Every sign on the standard keyboard

- **GIVEN** the standard keyboard is chosen in any layout
- **WHEN** the user looks at it
- **THEN** every digit and every symbol of the course of symbols has a key, alone or with Shift

#### Scenario: Shift without outer columns

- **GIVEN** the keyboard is shown
- **WHEN** the user picks the Ferris Sweep
- **THEN** space, Enter and Shift are under the thumbs
