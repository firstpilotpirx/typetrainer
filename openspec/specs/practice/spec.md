# practice Specification

## Purpose

Let the user train one thing at a time: letters by row or hand, frequent letter combinations of one size, words of one
size, numbers or symbols.

## Requirements

### Requirement: Choice of practice

The program SHALL give practice of letters, of letter combinations, of words, of numbers and of symbols, each in
groups. It SHALL take single letters, combinations, digits or symbols of a group. The page SHALL offer the same things
as lessons (`lessons`), not as practice.

#### Scenario: Group without words

- **GIVEN** the user's own word list holds no long word
- **WHEN** the user chooses long words
- **THEN** the trainer says that the list has no such word
- **AND** no practice can be started from that group

### Requirement: Groups of letters and words

Letters SHALL come as all, top row, home row, bottom row, left hand and right hand, by the places of a US keyboard.
Words SHALL come as all, short (up to 4 letters), medium (5 to 7) and long (8 and more).

#### Scenario: Long words

- **GIVEN** the user chose long words at random
- **WHEN** practice starts
- **THEN** every word of the text has 8 letters or more

### Requirement: Groups of combinations

The trainer SHALL offer the 48 most frequent combinations of 2, of 3, of 4 and of 5 letters. A combination SHALL be as
frequent as all words of the list that hold it are together in real text. With the user's own list, where every word
counts the same, that is the number of words that hold it.

#### Scenario: Groups of combinations

- **GIVEN** the settings name no word list
- **WHEN** the user chooses combinations of 2 letters
- **THEN** 48 combinations of 2 letters are shown and the first three are "th", "he" and "in"

#### Scenario: Combinations of the user's own list

- **GIVEN** the user's own word list
- **WHEN** the user chooses combinations of 4 letters
- **THEN** the 48 combinations of 4 letters held by the most words are shown, the most frequent first

### Requirement: Numbers

Numbers SHALL come as all, left hand (1 to 5) and right hand (6 to 0). The text of random practice SHALL hold only
numbers of 1 to 4 trained digits; no practice of numbers SHALL have a warm-up. The groups of the first step of
`mistake-practice` are no warm-up.

#### Scenario: Numbers of the left hand

- **GIVEN** the user chose numbers of the left hand
- **WHEN** practice starts
- **THEN** the text holds only numbers of the digits 1 to 5

### Requirement: Symbols

Symbols SHALL come as all, punctuation, brackets and signs; together every symbol of a US keyboard. After a warm-up of
only the trained symbols, real words SHALL carry them, in random practice every word, where writing uses them: a mark
after a word, a pair of brackets or quotes around it, a sign between or beside words and numbers. Practice by the steps
of `mistake-practice` SHALL carry the symbols as its steps say.

#### Scenario: Brackets

- **GIVEN** the user chose brackets
- **WHEN** practice starts
- **THEN** the text begins with groups of only brackets
- **AND** every later word stands inside a pair of brackets

### Requirement: Symbols on any layout

A symbol typed with Option SHALL be judged like any other letter, right or wrong. A dead key, which gives no symbol by
itself, SHALL count as the expected symbol when that is one of `^`, `~`, `'`, `"` and the backquote.

#### Scenario: Symbol typed with Option

- **GIVEN** the next letter of the text is "["
- **WHEN** the user types "[" with Option
- **THEN** the letter is shown as right

#### Scenario: Wrong symbol typed with Option

- **GIVEN** the next letter of the text is "["
- **WHEN** the user types "{" with Option
- **THEN** the letter is shown as wrong

#### Scenario: Dead key

- **GIVEN** the next letter of the text is "~"
- **WHEN** the user presses a dead key
- **THEN** the letter is shown as right

### Requirement: Warm-up

A practice of letters, combinations or symbols SHALL begin with a warm-up of only the trained ones, a fifth of the text
but at most 20 groups, and go on with real words. A practice of words SHALL have no warm-up. Practice by the steps of
`mistake-practice` SHALL have no such warm-up: its first step takes its place.

#### Scenario: Combinations of a group

- **GIVEN** the user chose combinations of 3 letters at random and no single one
- **WHEN** practice starts
- **THEN** the text begins with combinations of that group
- **AND** every later word holds one of them

### Requirement: Words of a practice

In random practice of letters or combinations every word after the warm-up SHALL hold a trained one. The same word
SHALL NOT
come twice in a row while the group has another; the word rules of normal tests SHALL NOT bind practice. Words SHALL be
in small letters, whatever the list holds, unless capital letters are on.

#### Scenario: Chosen letters

- **GIVEN** the user chose the letters "r" and "b"
- **WHEN** practice starts
- **THEN** the text begins with groups of only "r" and "b"
- **AND** every later word holds "r" or "b"

### Requirement: Words of a row or a hand

In random practice of a row or a hand the words SHALL be made of its letters only. When the list has fewer than 100
such words, the words
with the largest share of its letters SHALL fill up to 100.

#### Scenario: Left hand

- **GIVEN** the list has at least 100 words of left-hand letters only
- **WHEN** practice of the left hand starts
- **THEN** every letter of the text belongs to the left hand

#### Scenario: Bottom row

- **GIVEN** the list has no word of bottom-row letters only
- **WHEN** practice of the bottom row starts
- **THEN** the text begins with groups of only bottom-row letters
- **AND** the later words are those with the largest share of bottom-row letters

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
tests. Practice by the steps of `mistake-practice` and the lessons of `lessons` SHALL have their own typing screen,
length and results where those capabilities say so.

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
go by the steps of `mistake-practice`. Each new text SHALL pick the mistakes again. The last choice SHALL be kept
while the page is open. The up to 3 worst mistakes of a single group SHALL stay to be asked for, for a combination
among every one of that size.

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
- **WHEN** a text of symbols by mistakes is asked for
- **THEN** the trainer says that there are too few samples and advises random practice first
- **AND** no text is made

#### Scenario: No mistakes in a group

- **GIVEN** the user typed the letters of the home row often and nearly always right
- **WHEN** a text of the home row by mistakes is asked for
- **THEN** the trainer says that this group has no weak spot now
- **AND** no text is made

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
- **THEN** a later line is of the step "N-grams" of "b"
