## MODIFIED Requirements

### Requirement: Practice by mistakes

Practice SHALL be full practice or practice of the user's mistakes, full practice first. Full practice SHALL offer the
kinds and their groups at random. Practice of mistakes SHALL offer all kinds together or one of them and SHALL go by
the steps of `mistake-practice`. Each new text SHALL pick the mistakes again. The last choice SHALL be kept while the
page is open. The up to 3 worst mistakes of a single group SHALL stay to be asked for, for a combination among every
one of that size.

#### Scenario: Mistakes of a group

- **GIVEN** the user often mistypes "ent" and "ing" and rarely other combinations of 3 letters
- **WHEN** the mistakes of the combinations of 3 letters are asked for
- **THEN** "ent" and "ing" are given with their share of right ones, the worse one first

#### Scenario: Two modes

- **GIVEN** the user opens practice
- **WHEN** the user changes from full practice to My mistakes and back
- **THEN** full practice shows its kinds, groups and items with the last choice kept

#### Scenario: The next text follows new mistakes

- **GIVEN** the user is in practice of letters by mistakes, and another letter has just become one of the 3 worst
- **WHEN** the user asks for a new text after the results
- **THEN** the new text trains that letter too

### Requirement: Text by mistakes

A text by mistakes that is asked for with a kind and a group, as earlier versions of the page did, SHALL begin with a
warm-up; half of the rest SHALL hold one of the trained mistakes, the worst most often. The rest SHALL be ordinary words
without them, while the list has such words, or in practice of numbers ordinary numbers without them.

#### Scenario: Words with the mistakes

- **GIVEN** the user's worst letters are "r" and "b"
- **WHEN** practice of letters by mistakes starts
- **THEN** the text begins with groups of only "r" and "b"
- **AND** half of the later words hold "r" or "b" and the others are ordinary words without them

#### Scenario: Numbers with the mistakes

- **GIVEN** the user's worst digit is "7"
- **WHEN** practice of numbers by mistakes starts
- **THEN** half of the numbers hold "7" beside other digits and the rest are numbers without it

### Requirement: Group without mistakes

A group with too few samples and a group without weak spots by mistakes SHALL each be told apart, and a text by mistakes
SHALL NOT be made for them.

#### Scenario: Too few samples

- **GIVEN** the user has typed no symbol yet
- **WHEN** the user chooses symbols by mistakes
- **THEN** the trainer says that there are too few samples and advises random practice first
- **AND** practice cannot be started

#### Scenario: No mistakes in a group

- **GIVEN** the user typed the letters of the home row often and nearly always right
- **WHEN** the user chooses the home row by mistakes
- **THEN** the trainer says that this group has no weak spot now
- **AND** practice cannot be started

### Requirement: Practice from the report

A chosen weak spot of the report SHALL start practice for that spot alone. One button SHALL start practice for the
listed weak combinations; without any, for the letters, then the words, then the symbols, then the numbers. Such
practice SHALL go by the steps of `mistake-practice`, and a new text SHALL train the same spots.

#### Scenario: One spot of the report

- **GIVEN** the report lists the combination "th"
- **WHEN** the user chooses it
- **THEN** practice of "th" is shown and its clock waits

#### Scenario: All listed spots

- **GIVEN** the report lists the combinations "th" and "ou"
- **WHEN** the user asks to practise the weak spots
- **THEN** practice of "th" and "ou" is shown and its clock waits

#### Scenario: Steps from the report

- **GIVEN** the user started practice of the letter "b" from the report
- **WHEN** the user types its first line well
- **THEN** a later line is of the step "Combinations" of "b"
