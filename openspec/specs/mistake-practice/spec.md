# mistake-practice Specification

## Purpose

Lead the user's worst mistakes from the movement of the fingers to real words, and let every typed line decide what
comes next.

## Requirements

### Requirement: Trained mistakes

The trainer SHALL pick the mistakes itself: the 2 worst letters, combinations and words, or the 3 worst mistakes of one
kind when the user names letters, combinations, words, numbers or symbols. A combination that holds or is held by a
worse picked one SHALL be passed over, and so SHALL a letter that no word of the list holds; it cannot be started
either. The choice SHALL show each picked mistake with its share of right ones.

#### Scenario: All kinds

- **GIVEN** the user has three weak letters, three weak combinations and three weak words
- **WHEN** the user opens Repeat
- **THEN** the 2 worst of each are shown with their shares, the worse one first

#### Scenario: One kind

- **GIVEN** the user has four weak letters
- **WHEN** the user names letters
- **THEN** the 3 worst letters are shown

#### Scenario: Overlapping combinations

- **GIVEN** the worst combinations are "robab", "roba" and "ght"
- **WHEN** the user opens Repeat
- **THEN** "robab" and "ght" are shown

### Requirement: Nothing to train

When there is nothing to pick, the trainer SHALL say whether there are too few samples or no mistakes now, and SHALL
NOT start.

#### Scenario: No samples yet

- **GIVEN** the user has typed nothing yet
- **WHEN** the user opens Repeat
- **THEN** the trainer says that there are too few samples and advises a lesson or a test first
- **AND** practice cannot be started

#### Scenario: No mistakes now

- **GIVEN** the user typed every letter often and nearly always right
- **WHEN** the user names letters
- **THEN** the trainer says that there is no weak spot now
- **AND** practice cannot be started

### Requirement: Steps

Every mistake SHALL go through the steps keys, combinations, words and mixed. No line SHALL hold more than 44 letters
with its spaces and its end; the order inside a line SHALL be random. When the word list has nothing for a step, the
nearest thing it has SHALL do.

#### Scenario: Width of a line

- **GIVEN** any mistake at any step
- **WHEN** its line is made
- **THEN** the line has at most 44 places, its spaces and its end among them

### Requirement: Steps of letters and combinations

A letter SHALL come in groups with the letter it is most often mixed up with, or else a frequent one; then in
combinations of 2 letters; then in words. A combination SHALL come with its letters turned round; then with one more
letter, as in words; then in words. In the mixed step every other word SHALL hold the mistake.

#### Scenario: Steps of a letter

- **GIVEN** the user often types "n" for "b"
- **WHEN** practice of "b" goes through its steps
- **THEN** the lines hold groups of only "b" and "n", then combinations with "b", then words with "b"
- **AND** in the line of the last step every other word holds "b"

#### Scenario: Steps of a combination

- **GIVEN** the trained mistake is "ob"
- **WHEN** its practice goes through its steps
- **THEN** the lines hold "ob" and "bo", then combinations of 3 letters with "ob", then words with "ob"
- **AND** in the line of the last step every other word holds "ob"

### Requirement: Steps of words

A word SHALL come in pieces of 3 letters; then in longer pieces; then whole beside words that share a piece with it. In
the mixed step every third word SHALL be the trained one.

#### Scenario: Steps of a word

- **GIVEN** the trained mistake is "probably"
- **WHEN** its practice goes through its steps
- **THEN** the lines hold its pieces of 3 letters, then longer pieces, then the word beside words that share a piece
- **AND** in the line of the last step every third word is "probably"

### Requirement: Steps of digits and symbols

A digit SHALL come in groups with another digit, then in numbers of 2 digits, then in longer ones. A symbol SHALL come
in groups with another one, brackets and quotes as pairs, then on short words, then on any word. In the mixed step
every other number or word SHALL hold the mistake.

#### Scenario: Steps of a digit

- **GIVEN** the trained mistake is "7"
- **WHEN** its practice goes through its steps
- **THEN** every line holds only digits, each group or number of the first three steps with a "7" or its partner

#### Scenario: Steps of a symbol

- **GIVEN** the trained mistake is "{"
- **WHEN** its practice goes through its steps
- **THEN** the first line holds only symbols and the later ones words that carry "{" with its pair

### Requirement: Share of a line

The share of a line SHALL be the share of its places that were typed right at the first try. Of several wrong letters
in a row only the first SHALL count as a mistake; the others SHALL count neither as right nor as wrong.

#### Scenario: Corrected letter

- **GIVEN** the user typed two wrong letters, far apart, in a line of 40 and corrected both
- **WHEN** the next line of that mistake is made
- **THEN** the step stays, because the corrected letters were not right at the first try

#### Scenario: Skipped letter

- **GIVEN** the user skipped one letter in the middle of a line of 40, so that five letters in a row were
  wrong, and went back
- **WHEN** the next line of that mistake is made
- **THEN** it is of the next step, because the row counts as one mistake

### Requirement: The line decides

At least 96 % SHALL open the next step of that mistake, under 90 % SHALL lead one step back, anything between SHALL
repeat the step with a new line. The first step has none before it. A line that was made before the result was known
SHALL NOT take a mistake back from a step it opened meanwhile.

#### Scenario: Line typed well

- **GIVEN** the line of the step "Keys" of "b" was typed with 97 % right
- **WHEN** the next line of "b" is made
- **THEN** it is of the step "Combinations"

#### Scenario: Line typed badly

- **GIVEN** the line of the step "Words" of "b" was typed with 85 % right
- **WHEN** the next line of "b" is made
- **THEN** it is of the step "Combinations"

#### Scenario: Line typed fairly

- **GIVEN** the line of the step "Words" of "b" was typed with 93 % right
- **WHEN** the next line of "b" is made
- **THEN** it is another line of the step "Words"

### Requirement: Mistakes take turns

The lines SHALL go round the mistakes that have not passed all steps, the kinds in turn. A mistake whose line of the
last step was typed well has passed and SHALL leave the round. When every mistake has passed, lines of the last step
SHALL follow for all of them until the time is over; a lesson ends then (`lessons`).

#### Scenario: Turns

- **GIVEN** the trained mistakes are "b", "r", "ob" and "probably"
- **WHEN** practice starts
- **THEN** the first four lines are of "b", "ob", "probably" and "r"

#### Scenario: Passed mistake

- **GIVEN** "b" and "ob" are trained and "b" has passed all steps
- **WHEN** the next lines are made
- **THEN** all of them are of "ob"

#### Scenario: All passed before the end

- **GIVEN** every trained mistake has passed and time is left
- **WHEN** the next lines are made
- **THEN** they are of the step "Mixed", the mistakes in turn

### Requirement: Endless text

Two more lines SHALL stand ready after the line that is typed, so that the user never waits. A line the page asks for
twice SHALL be the same. When the trainer stops and starts again during practice, practice SHALL go on where it was.

#### Scenario: Lines ahead

- **GIVEN** the user types the third line
- **WHEN** the line ends
- **THEN** the fourth line is typed at once and a sixth one follows it

#### Scenario: Trainer stops during practice

- **GIVEN** the user types in practice of six mistakes, and the last three had no line yet
- **WHEN** the trainer stops and starts again
- **THEN** the next lines are of these three, and later ones follow from the lines typed before
- **AND** the journal holds every key once

### Requirement: Screen of the steps

While the user types, the screen SHALL show the mistake of the current line, its four steps with the current one
marked, and the share of the last finished line. Practice of mistakes SHALL last 5 minutes unless the user chooses
another length before typing. Everything else SHALL be as in a normal test.

#### Scenario: Step on the screen

- **GIVEN** the user types a line of the step "Words" of "b"
- **WHEN** the user looks at the screen
- **THEN** "b" is shown, "Keys" and "Combinations" are marked as done and "Words" as the current step

#### Scenario: Last line

- **GIVEN** the user typed a line with 97 % right
- **WHEN** the next line begins
- **THEN** the screen says "Last line 97 %"

#### Scenario: Length of practice

- **GIVEN** the user never chose a length for practice of mistakes
- **WHEN** it is opened
- **THEN** its clock waits at 5 minutes and the lengths of a normal test can be chosen
- **AND** a normal test keeps its own length

### Requirement: Results of the steps

After practice of mistakes the results SHALL show, beside speed, accuracy and consistency, every mistake with a
finished line: the share of its first and of its last line, and whether it passed or at which step it stopped. For a
passed mistake the last line SHALL be the one it passed with. When no line was finished, the results SHALL say so.
The user SHALL be able to start again with mistakes picked anew.

#### Scenario: Passed and stopped

- **GIVEN** "b" passed all steps, from 84 % to 97 %, and "ght" got a line of 80 % and then one of
  92 % in the step "Words"
- **WHEN** the time is over
- **THEN** the results show "b" from 84 % to 97 % as passed and "ght" from 80 % to 92 % as stopped at "Words"

#### Scenario: Mistake without a finished line

- **GIVEN** the user stopped before the first line of "through" was finished
- **WHEN** the results are shown
- **THEN** "through" is not among the trained mistakes

#### Scenario: Practise again

- **GIVEN** the results of Repeat are shown and "b" is no longer among the worst
- **WHEN** the user practises again
- **THEN** the mistakes are picked anew and "b" is not among them
