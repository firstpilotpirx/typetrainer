## MODIFIED Requirements

### Requirement: Groups of combinations

The trainer SHALL offer the 12 most frequent combinations of 2, of 3, of 4 and of 5 letters. A combination SHALL be as
frequent as all words of the list that hold it are together in real text. With the user's own list, where every word
counts the same, that is the number of words that hold it.

#### Scenario: Groups of combinations

- **GIVEN** the settings name no word list
- **WHEN** the user chooses combinations of 2 letters
- **THEN** 12 combinations of 2 letters are shown and the first three are "th", "he" and "in"

#### Scenario: Combinations of the user's own list

- **GIVEN** the user's own word list
- **WHEN** the user chooses combinations of 4 letters
- **THEN** the 12 combinations of 4 letters held by the most words are shown, the most frequent first
