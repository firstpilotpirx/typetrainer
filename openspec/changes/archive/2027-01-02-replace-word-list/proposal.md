## Why

The built-in word list is old and has no order of frequency. It comes from a spell checker's word groups, part of it
picked evenly over the alphabet: it holds "aardvark" and lacks "internet", "email" and "website". The combinations to
learn are counted by how many words of this list hold them, so "th" stands at place 63 and "he" at place 48, and the
course of 2 letters offers neither. The user trains what they seldom type.

The user asked for a modern list of frequently used words with terms of IT, programming and engineering, of 10 to 15
thousand words, and for all lessons to be made again from it.

## What Changes

- The built-in list becomes 15,000 words: 13,500 frequent English words and 1,500 terms of IT, programming and
  engineering. The user saw the draft and took it.
- Every built-in word carries how often it stands in real text.
- Combinations of 2 to 5 letters are ranked by how often they stand in real text, not by how many words hold them. The
  first ones of 2 letters become th, he, in, an, er, re, on, at, nd, ou, to, en.
- 48 combinations of each length are offered instead of 12, so the course of combinations has 196 lessons instead of 52.
- Every lesson, practice by steps and choice of combinations is made from the new list and the new order.
- A list of the user's own stays a plain file with one word per line; each of its words counts the same, as today.
- The sources and the licence of the list are named in the repository.

Current stage: idea. Target stage: MVP.
Scope: the built-in list, the frequencies in it, the order and the number of combinations, the notes on sources and licence.
Acceptance bar: the course of 2 letters begins with th, he, in; tests hold words such as "internet" and "compiler"; every
lesson that is offered can be typed to its end.
Out of scope: which words a test picks (still at random, each word with the same chance); frequencies in the user's own
list; a switch to turn the terms off; lessons for terms only; other languages.
Interface: none (the screens stay as they are; the words and combinations in them change, and the same grid holds more lessons).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `word-list`: the size and content of the built-in list.
- `practice`: combinations are ranked by their frequency in text, and 48 of each length are offered.
- `lessons`: the course of combinations has a lesson for each of them.

## Impact

- The built-in list file, its source note and licence; the script that made the old list goes.
- The typing component's core: a word has a frequency, and the ranking of combinations uses it.
- The list file is under CC BY-SA 4.0, as its sources ask; the program's code stays under MIT or Apache-2.0.
- Lessons passed for a combination that is no longer offered are kept in the journal but not shown in a course.
- Weak combinations and words of the past are counted against the new list, so old statistics change a little.
- No change of the API or of the journal's format.

## Decided

| Question | Chosen | By |
| --- | --- | --- |
| Source of frequent words | wordfreq: many kinds of text up to 2021, before generated text filled the web | the user, from named sources |
| Source of terms | the software terms of cspell and topic lists of Wiktionary | the user, from named sources |
| Size | 15,000 | the user asked for 10 to 15 thousand at least |
| Names of people and most places, rude words, British doubles of American words | left out | the agent, in the draft the user took |
| Number of combinations | 48 of each length: the first 48 pairs are 55 % of all pairs in text, the first 12 only 24 %; with the mix they fill 7 rows of 7 | the user asked for more of every length; the number by the agent |
| Order of combinations | by frequency in text | the user, with the draft |

## Replaced decisions

The list of the archived change `add-trainer-foundation` (5000 words of SCOWL), and of the archived
changes `add-practice` and `add-lessons` the ranking by number of words and the number of 12 combinations.

## Release

SemVer: MINOR — new words and lessons for the user.
Target version: 0.13.0.
