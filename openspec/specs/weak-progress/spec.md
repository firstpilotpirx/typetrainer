# weak-progress Specification

## Purpose

Show how the letters, combinations and words that were weak get learned over a day, a week, a month, a year and all time:
how many are weak, learned and new, and the share of right ones of each then and now.

## Requirements

### Requirement: Weak spots of a period

The trainer SHALL show for a period the letters, the combinations or the words that were weak by mistakes at any time in
it, by the rules of `weak-spots`, as they stood at the end of each day. Tests and practice SHALL count together. Spots
weak only by slowness SHALL NOT be shown.

#### Scenario: Weak before the period

- **GIVEN** "b" became weak two months ago and is weak still
- **WHEN** the user chooses the month
- **THEN** "b" is among the weak letters

#### Scenario: Learned before the period

- **GIVEN** "r" was weak two months ago and was learned six weeks ago
- **WHEN** the user chooses the month
- **THEN** "r" is not shown

#### Scenario: Practice counts

- **GIVEN** "b" was weak and the user typed it without a mistake only in practice, on three days
- **WHEN** the weak letters are shown
- **THEN** "b" is shown as learned

### Requirement: Learned, new and weak

Each kind SHALL show how many spots are weak at the end of the period, how many of those shown were learned in it, and
how many are new: not weak when it began and weak at its end. A spot is learned when it is not weak at the end,
whichever rule of `weak-spots` ended it.
When nothing was typed before the period, as for all time, none SHALL be new.

#### Scenario: Counts of the month

- **GIVEN** 9 letters were weak a month ago, 4 of them are not weak now, and one other became weak
- **WHEN** the user chooses the month
- **THEN** the letters show 6 weak, 4 learned and 1 new

#### Scenario: Weak again

- **GIVEN** "n" was weak when the month began, was learned in it and is weak again
- **WHEN** the user chooses the month
- **THEN** "n" counts as weak, neither as learned nor as new

#### Scenario: First month of a new user

- **GIVEN** the user began to type two weeks ago and 5 letters are weak
- **WHEN** the user chooses the month
- **THEN** the letters show 5 weak and none new

### Requirement: Then and now

Every shown spot SHALL have its share of right ones then and now and its state: learned, better, worse, the same or new.
Then is the share it was weak with when the period began, or when it became weak in it; now is that of the last 3 days it
was typed, when they hold enough samples, else of all its samples; a spot not typed since then SHALL keep the same share
now. Both SHALL be compared as shown, in whole percent.

#### Scenario: Better but weak

- **GIVEN** "b" was right in 82 % when the month began and is right in 91 % on the last 3 days it was typed
- **WHEN** the weak letters of the month are shown
- **THEN** "b" shows 82 % then, 91 % now, and that it is better

#### Scenario: Learned letter

- **GIVEN** "r" was right in 88 % when the month began and is right in 99 % on the last 3 days it was typed
- **WHEN** the weak letters of the month are shown
- **THEN** "r" shows 88 % then, 99 % now, and that it is learned

#### Scenario: Not typed in the period

- **GIVEN** "zebra" was weak when the week began and was not typed in it
- **WHEN** the user chooses the week
- **THEN** "zebra" shows the same share then and now, and that it is the same

#### Scenario: Order

- **GIVEN** weak and learned letters are shown
- **WHEN** the user looks at the list
- **THEN** the weak ones come first, the smallest share now first, and the learned ones after them

### Requirement: Long lists of weak spots

At most the first 200 weak spots of a kind SHALL be listed, and the page SHALL say how many there are.

#### Scenario: More weak spots than fit

- **GIVEN** 250 combinations were weak in the year
- **WHEN** the user chooses the year and the combinations
- **THEN** the first 200 are listed and the page says that there are 250

### Requirement: Number of weak spots over time

The page SHALL draw how many spots of the chosen kind were weak over the period, with the points of
`progress-statistics`, for the day one for each test or practice. Each point SHALL show the number at its end.

#### Scenario: Fewer from week to week

- **GIVEN** 9 letters were weak in the first days of the month and 6 are now
- **WHEN** the user chooses the month
- **THEN** the line goes from 9 to 6

#### Scenario: All time

- **GIVEN** the user has typed for two years
- **WHEN** the user chooses all time
- **THEN** the line shows the number of weak letters at the end of each quarter with a test

### Requirement: Progress of one weak spot

A click on a spot SHALL draw its share of right ones over the period in place of the number of weak ones, tests and
practice together, until the user goes back or chooses another kind.

#### Scenario: One letter

- **GIVEN** the weak letters of the month are shown
- **WHEN** the user clicks "b"
- **THEN** the line shows the share of right "b" over the month

#### Scenario: Back to all

- **GIVEN** the line of "b" is shown
- **WHEN** the user goes back
- **THEN** the number of weak letters over time is shown again

### Requirement: Nothing weak

When no spot of a kind was weak in the period, the page SHALL say so; when too little was typed to judge one, it SHALL
say that more tests are needed.

#### Scenario: No weak words

- **GIVEN** the user typed many words right and none was weak in the week
- **WHEN** the user chooses the week and the words
- **THEN** the page says that no word was weak in this period

#### Scenario: New user

- **GIVEN** the user typed one short test
- **WHEN** the weak spots are shown
- **THEN** the page says that there are too few samples yet
