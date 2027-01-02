# Requirements

What version 1 of typetrainer does. The OpenSpec specs under `openspec/specs/` replace a line here once its change is archived.

## Words and modes

1. **Words:** real, frequent English words, none invented; about 15,000 with terms of IT, programming and
   engineering, so normal tests rarely repeat one. Words from recent tests are avoided while others are available.
2. **Language:** English only. The word list is replaceable, so another language can come later.
3. **Normal test:** random words for 30 seconds, 1, 2, 3, 4 or 5 minutes, or a length of the user's own from
   10 to 300 seconds.
4. **Courses (learn):** letters by row, frequent combinations of 2, 3, 4 and 5 letters, words by length, numbers and
   symbols, each a course of short lessons: one for every letter, combination, digit and symbol, and mixes of a row, a
   hand, a group or all. A lesson goes from keys over combinations and words to mixed text, each typed line decides the
   next step, and it ends when everything in it passed the last step. Every lesson is open at any time; the page shows
   which are passed, how far a begun one came and which passed ones go wrong again, and offers the next one. Several
   lessons can be typed together. Capital letters can be turned on. The rows and hands of the letters are those of the
   chosen layout, QWERTY, Colemak, Colemak-DH or Dvorak, and what is passed in them counts for each layout on its own;
   the other courses do not depend on it.
5. **Repeat:** a place of its own trains the worst mistakes the program picks: 2 letters, 2 combinations and 2 words, or
   3 of one kind, by the steps of a lesson, for a chosen time. The mistakes take turns; the results show how far every
   mistake came. One button under the report trains the listed weak combinations so; without any, the letters, then the
   words, the symbols, the numbers.
6. **Enter at the end of a line:** a switch under the text, off at first, for tests and practice: the last place of each
   line needs Enter instead of the space. Enter counts like that space, can be among the confusion pairs and is no weak
   spot. The choice is kept for the next start.

## Journal

1. Every key press and release inside the trainer, and only there, is recorded: time, expected letter, typed letter,
   word, position, test, mode, correction.
2. The journal is append-only. Nothing is deleted, so a later report also covers old tests.
3. The journal is never kept in browser storage or in this repository.

## Reports and statistics

1. **After a test:** speed, accuracy and consistency; up to 3 weak letters, combinations, words, and numbers and
   symbols, over all tests or only this one; up to 4 confusion pairs ("expected `e`, typed `i`, 6 times").
2. **From the report:** a click on a weak spot starts its lesson.
3. **Over time:** a page of its own for a day, a week, a month, a year or all time: speed, accuracy and consistency with
   their difference to the period before, and the progress of one of them; overall, per letter, per combination and per
   word. Three tables list the letters, combinations and words with their accuracy and speed, the worst first.
4. **Review of a test:** every finished test and practice, also an old one, shows its text with each place right,
   corrected or left wrong, and its mistakes: the word, the needed and the typed letters, the erased letters and how it
   ended; with the numbers of correction and the time corrections took. The results lead to it, and so does the history:
   the tests of a period, the newest first, with the numbers of correction of them all.
5. **Progress of the weak spots:** for letters, combinations and words apart, how many are weak at the end of a period,
   how many were learned in it and how many are new, their number over time, and each one with its share of right ones
   then and now.
6. **On the keyboard:** the page of statistics and the report show the letters on a picture of the user's keyboard, the
   weaker the redder, by accuracy or speed. The user chooses a standard keyboard, a Dactyl 3×5, 3×6 or 4×6,
   another split one (Totem, Corne 3×5 or 3×6, Ferris Sweep, Lily58, Sofle, Kyria, ErgoDox, Moonlander) or the Planck,
   and QWERTY, Colemak, Colemak-DH or Dvorak; both choices are kept. A click on a letter shows its progress or, after a
   test, starts its lesson.
7. **For an agent:** a command prints the same statistics as JSON, the progress of the weak spots and the tests too, and
   a skill tells an agent how to open the trainer and how to answer a question about progress.

## Counting rules

- A corrected error still counts as an error.
- Several wrong letters in a row are one mistake: only the first counts.
- Pauses of more than 2 seconds are left out of letter latency.
- A spot is called weak over all tests only with enough samples: 10 for a letter, 5 for a combination, a digit or a
  symbol, 2 for a word.
- A spot is weak when less than 95 % of its samples are right, over all of them or over the last 3 days it was typed, or
  when it takes at least one and a half times the average time of its kind; mistakes come before slowness.
- A spot weak by mistakes is learned when at least 98 % of enough samples of the last 3 days it was typed are right.
- In a lesson and in Repeat the share of a line is the share of its places right at the first try: at least 96 % opens the
  next step, under 90 % leads one step back.
- Weak spots are counted from normal tests and practice alike.
- Progress uses normal tests only; practice statistics are kept apart, since practice is harder. The progress of the
  weak spots alone counts both together, since practice is where they are learned.
- The progress of the weak spots holds those weak by mistakes, not by slowness, at the end of the day before the period
  or of a day in it. One is new when it was not weak before the period and something was typed before it.
- A mistake is corrected when its place is right at the end of the test. The time of corrections runs from its first
  wrong letter to the right one in its place; time in which two are open counts once.
- The transition from the previous letter is counted, not only the letter.

## Screen

1. Only the text and its letters, until the user turns the keyboard on: then the chosen keyboard stands below the text,
   without numbers, and marks the next key and the pressed ones, right or wrong. It is off at first; lessons and Repeat
   share one kept choice, tests have their own.
2. While a wrong letter stands in the text, the typed letter is shown small below the expected one, in tests and in
   practice; a typed space is shown as ␣, Enter as ↵. The expected letter stays readable and the text does not move.
3. What is typed is judged by the final letters the page receives, whatever the keyboard layout; the chosen layout
   places the letters on the picture and arranges the course of letters.

## Platform

- Works in the browser, offline, with no account; macOS first.
- On macOS the released version can run all the time at one link: it starts after a login and after a crash, and moves to
  each new release by itself. A test under way is not broken off, and a version that does not start is taken back. Three
  commands turn it on, turn it off and show its state.
- An open page loads a new version by itself and stays at the same place with the same choices.

## Decisions

| Question | Chosen | Why | Rejected |
| --- | --- | --- | --- |
| Places of the page | Test (check), Courses (learn), Repeat (repeat what goes wrong), Statistics | one place for each purpose: a letter is not trained in two places by different rules | Practice with two modes; courses beside Practice; one button that decides all |
| Shape of the program | one Rust program that serves a React page built into it | the page is faster to build well in React; Node.js is needed only to build | everything in Rust, the page included: charts and reports take longer |
| Where it lives | its own repository | a typing trainer has its own releases and checks | a package of a larger toolkit |
| Storage | journal in JSONL, settings in YAML, outside the repository; choices made on the page in a YAML file of the program beside the journal | easy to append, to read and to back up | SQLite: needs a schema and migrations |
| Statistics | computed from the journal by the Rust program, never stored | one set of counting rules for the page and for agents | an agent reading the raw journal: its numbers may differ from the report |
| Agent access | the agent starts the server and reads statistics as JSON through a command of the same program | works with any agent that can run a command | a separate statistics tool |
| Permanent run | the service manager of macOS starts a copy of the released program; the release on this computer replaces it | the link always opens, and work in a checkout never touches the running trainer | the user or an agent starts each version; a regular check for new versions over the network |

## Out of scope for version 1

Languages other than English, code, games, rankings.

## Version 1 is done when

- One command starts the program.
- A user can run a normal test, see the report and start weak-spot practice from it.
- Statistics are still there after a restart.
- Tests cover the counting rules and the choice of words.
- The whole flow was checked in a browser.
