## MODIFIED Requirements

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
