## Why

A single letter can be trained in two ways today, in Full practice and in My mistakes, by different rules, and neither
shows what is learned already or what comes next. Lessons added beside them would be a third place for the same letter.

The user asked to think the whole trainer through, so that letters, combinations, words and repetition follow one
consistent scheme, and picked that scheme from drawn options: learn, repeat, check.

## What Changes

- The menu gets one place for each purpose: Test (check), Courses (learn), Repeat (repeat what goes wrong) and
  Statistics. Practice goes; every letter, combination, digit and symbol it trained
  is in Courses or in Repeat.
- Courses: letters, combinations, words, numbers and symbols. A course has parts, a part has lessons: one for each
  letter, combination, digit or symbol, and mixes of the whole part.
- A lesson goes by the steps practice of mistakes already has (keys, combinations, words, mixed) and ends when the last
  step is passed, not when a time is over.
- Every lesson is open at any time. The page shows which are passed, how far a begun one came, which passed ones go
  wrong again, and offers the next one.
- Several lessons of a course can be picked and typed together. Capital letters can be turned on.
- Repeat is the former My mistakes, with its rules unchanged, in a place of its own.
- A single weak spot of the report and a key of the keyboard open the lesson of it.

Current stage: idea. Target stage: MVP.
Scope: the menu, courses and lessons with what is passed, the move of My mistakes to Repeat, lessons from the report.
Acceptance bar: the user can start a lesson for any single letter and for combinations of 2, 3 and 4 letters, finds every
kind of training in the chosen scheme, and sees after a restart which lessons are passed.
Out of scope: how normal tests and Repeat choose their text; lessons that follow a calendar; languages other than
English; removing the calls that only the former Practice page used (the API check refuses a removal).
Interface: web (the menu, Courses, Repeat, the typing screen and the results of a lesson); mock agreed: [mock](mock/index.tsx),
by the unattended run after the user picked the scheme from drawn options and asked for no more questions.

## Capabilities

### New Capabilities

- `lessons`: courses of lessons for letters, combinations, words, numbers and symbols, their steps, and what is passed.

### Modified Capabilities

- `practice`: the page no longer offers full practice; a spot of the report opens a lesson.
- `mistake-practice`: My mistakes becomes the place Repeat.
- `key-journal`: a lesson is told apart.
- `typing-test`: the typing screen shows the time passed in a lesson.
- `keyboard-map`: a key starts the lesson of its letter.

## Replaced decisions

The user's pick of 2027-01-02 replaces items 4 and 5 of `docs/product/requirements.md` § Words and modes (chosen practice
and the two modes), items 2 and 6 of its § Reports and statistics where they name practice, and the decision "Modes" of
the archived change `add-mistake-ladder`.

## Impact

- The page: the menu, a screen of courses, the typing screen and the results of a lesson.
- The program: the list of lessons with what is passed, the start of a lesson, its end; new optional fields of the API
  and of the journal. Nothing is removed from either.
- A version before this one skips lessons in the journal as it skips lines it does not know.

## Decided

| Question | Chosen | By |
| --- | --- | --- |
| How all training is arranged | Test, Courses, Repeat, Statistics; courses with lessons inside | the user, from drawn options |
| Order of letters | home row, top row, bottom row; any lesson open at any time | proposed, not objected |
| Lesson text | the four steps of practice of mistakes | the user, with the scheme |
| Which combinations | the 12 most frequent of 2, 3, 4 and 5 letters, as in practice | the user, with the scheme |
| When a lesson is passed | its last step is passed; that stays, and a passed lesson that goes wrong again says so | the user, with the scheme |
| Do lessons count | as practice: in weak spots, never in the progress of tests | the rule of `progress-statistics` |
| Several letters at once | several lessons picked and typed together | the unattended run |
| One change or two | one: lessons without the scheme would be a third place | the unattended run |

## Release

SemVer: MINOR — new lessons for the user; every letter, combination, digit and symbol can still be trained; practice of a
chosen length for one group gives way to its mix.
Target version: 0.11.0.
