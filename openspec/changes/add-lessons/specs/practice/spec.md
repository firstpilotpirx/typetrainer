## MODIFIED Requirements

### Requirement: Choice of practice

The program SHALL give practice of letters, of letter combinations, of words, of numbers and of symbols, each in
groups. It SHALL take single letters, combinations, digits or symbols of a group. The page SHALL offer the same things as lessons (`lessons`), not as practice.

#### Scenario: Group without words

- **GIVEN** the user's own word list holds no long word
- **WHEN** the user chooses long words
- **THEN** the trainer says that the list has no such word
- **AND** no practice can be started from that group

### Requirement: Capital letters

Full practice of letters, combinations and words SHALL take a wish for capital letters, off by default. When it is
on, about every third word or group of the text, at random places, SHALL begin with a capital letter. A small letter
typed for a capital one, or the other way round, SHALL be a mistake. Practice by the steps of `mistake-practice` SHALL
hold small letters only and SHALL take no such wish, but for the lessons of `lessons`.

#### Scenario: Capitals on

- **GIVEN** the user turned capital letters on
- **WHEN** practice of words starts
- **THEN** about a third of the words begin with a capital letter and the others hold none

#### Scenario: Small letter for a capital one

- **GIVEN** the next letter of the text is a capital "T"
- **WHEN** the user types "t"
- **THEN** the letter is shown as wrong

#### Scenario: No capitals for numbers and symbols

- **GIVEN** the user turned capital letters on
- **WHEN** the user chooses numbers or symbols
- **THEN** the words of the text hold no capital letter

### Requirement: Practice runs like a test

Practice SHALL have the lengths, the typing screen, the keys and the results of a normal test, and SHALL say on the
typing screen what is trained. A new text SHALL keep the choice. Practised words SHALL NOT count as words of recent
tests. Practice by the steps of `mistake-practice` and the lessons of `lessons` SHALL have their own typing screen, length and
results where those capabilities say so.

#### Scenario: New practice text

- **GIVEN** the user is in practice of the home row
- **WHEN** the user asks for a new text
- **THEN** another text of the home row is shown and its clock waits

#### Scenario: Back to the choice

- **GIVEN** the results of practice of the worst letters are shown
- **WHEN** the user opens Repeat again
- **THEN** the choice of mistakes is shown with letters still chosen

#### Scenario: Practice leaves tests alone

- **GIVEN** the user practised some words
- **WHEN** a normal test starts
- **THEN** these words may be in it

### Requirement: Practice by mistakes

Practice of mistakes SHALL have a place of its own, Repeat. It SHALL offer all kinds together or one of them and SHALL
go by the steps of `mistake-practice`. Each new text SHALL pick the mistakes again. The last choice SHALL be kept while the
page is open. The up to 3 worst mistakes of a single group SHALL stay to be asked for, for a combination among every
one of that size.

#### Scenario: Mistakes of a group

- **GIVEN** the user often mistypes "ent" and "ing" and rarely other combinations of 3 letters
- **WHEN** the mistakes of the combinations of 3 letters are asked for
- **THEN** "ent" and "ing" are given with their share of right ones, the worse one first

#### Scenario: Two modes

- **GIVEN** the trainer is open
- **WHEN** the user opens Repeat
- **THEN** only the picked mistakes and their kinds are offered, without groups or single items

#### Scenario: The next text follows new mistakes

- **GIVEN** the user is in practice of letters by mistakes, and another letter has just become one of the 3 worst
- **WHEN** the user asks for a new text after the results
- **THEN** the new text trains that letter too

### Requirement: Practice from the report

A chosen weak spot of the report SHALL start the lesson of it (`lessons`), also of a word, which has none in a course.
One button SHALL start practice for the
listed weak combinations; without any, for the letters, then the words, then the symbols, then the numbers. Both
SHALL go by the steps of `mistake-practice`, and a new text SHALL train the same spots.

#### Scenario: One spot of the report

- **GIVEN** the report lists the combination "th"
- **WHEN** the user chooses it
- **THEN** the lesson of "th" is shown and its clock waits

#### Scenario: All listed spots

- **GIVEN** the report lists the combinations "th" and "ou"
- **WHEN** the user asks to practise the weak spots
- **THEN** practice of "th" and "ou" is shown and its clock waits

#### Scenario: Steps from the report

- **GIVEN** the user started the lesson of the letter "b" from the report
- **WHEN** the user types its first line well
- **THEN** a later line is of the step "Combinations" of "b"
