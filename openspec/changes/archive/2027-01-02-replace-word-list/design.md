## Context

The built-in list is a text file compiled into the program, one word per line. `WordListValueObject` keeps its words in
alphabetical order, and `FrequentCombinationsDomainService` ranks combinations by the number of words that hold them.
Three callers rank: the groups of combinations in the catalogue, the longer pieces of a step, and the frequent letter a
new letter is first typed with. `just check` refuses floating-point numbers in the code.

## Goals / Non-Goals

**Goals:** one rule of frequency for every lesson, step and choice; the user's own list works as before.

**Non-Goals:** frequencies in the user's own file; a weighted choice of the words of a test; new fields of the API.

## Decisions

| Question | Chosen | Why | Rejected |
| --- | --- | --- | --- |
| Source of frequent words | wordfreq, its large English list with data up to 2021 (CC BY-SA 4.0) | joins subtitles, news, books, encyclopedia and web text up to 2021; holds "internet", "app" and "podcast" | newer web corpora: full of generated text; the lists of Leipzig: their licence could not be read |
| Source of terms | `@cspell/dict-software-terms` 5.4.16 (MIT) and topic lists of Wiktionary (CC BY-SA 4.0): engineering, mechanical and electrical engineering, electronics, computing, programming, software engineering, networking, read on 2 January 2027 | kept up to date; the licences fit one list | word lists of theses: no clear licence |
| Which terms | the 1,500 most frequent in wordfreq that are not among the 13,500, with basic terms of engineering picked by hand from wordfreq | a term nobody writes is no use to train | all 6,700 |
| Left out | names, rude words, abbreviations that are hardly typed, British spellings with a common American double, words over 14 letters | the user trains plain American words | keeping whatever is frequent |
| How the list is kept | the finished file in the repository, edited by hand from now on; `scripts/make-word-list.sh` is deleted | names and odd words were sorted out by reading, which no script repeats | a script that needs hand-made lists of exceptions and a dictionary of macOS |
| Form of the file | `word<TAB>frequency`, in alphabetical order; the frequency is a whole number, uses per billion words, at least 1 | no floating-point numbers; a diff shows one word per line | a second file with frequencies: the two could differ |
| Frequency in the core | the word list holds a frequency for each word; a word without one counts 1; a repeated word, also one that differs only in capitals, counts once, with the highest of its frequencies | the user's own list gives exactly the order it gives today | a separate port for frequencies |
| A combination twice in one word | counts once for the word | the order of the user's own list stays as it is | every place |
| Number offered | 48 of each length; the longer pieces of a step stay at most 12 | see the proposal; a step is one line and needs no more | 12 for both; every combination of the list |
| Mix of a length | takes all 48, one line each, as every mix does | one rule for all mixes; the mix of all symbols has 32 already | a mix of a random part |
| Who ranks | the one service, now given the frequencies; all three callers use it | the steps of "th" bring "the" and "tha" first, as in text | ranking only the courses by frequency |
| User's own file with a tab | as today: an entry with a space or tab inside is no word | a plain file of words stays the one form | reading frequencies from it |

The new order, counted from the finished list: 2 letters: th he in an er re on at nd ou to en.

### Licences

`words/SOURCE.md` names the three sources, their versions, authors and licences, what was changed, and that the list file
is under CC BY-SA 4.0. `words/NOTICES.txt` holds the credits wordfreq asks to pass on and the MIT text of cspell.
`SCOWL-COPYRIGHT.txt` goes. `README.md` says that the list has a licence of its own.

### Words of a test

The choice stays random with equal chances. About one word in ten is a term.

## Test levels

| Scenario | Level |
| --- | --- |
| Built-in words | slice |
| Words of today and terms | slice |
| Own list | component, real file |
| Missing or empty list | component, integration of the file adapter |
| Groups of combinations | slice |
| Combinations of the user's own list | slice |
| Course of combinations | unit |
| Course of letters | unit (unchanged) |
| Passed lessons of a course | unit (unchanged) |

Unit tests: the ranking by frequency and its ties, the frequencies of the word list, the courses from the built-in list
(196 lessons of combinations), every offered combination has words for all its steps, the form and size of the built-in
file, and that it holds no blocked word.

## Risks / Trade-offs

- [A name or an odd word is still in the list] → a line of a text file to delete; the test of the size changes with it.
- [Lessons passed for combinations that are no longer offered vanish from the courses] → they stay in the journal and come
  back if the combination does.
- [Pieces such as "peopl" are offered for 5 letters] → they are what frequent words hold, as before with other pieces.
- [A mix of 48 takes about ten minutes] → it can be stopped; the single lessons are short.
- [Three times as many words to search at start] → the start is measured in the component tests' time; no cache is added.
- [Share-alike licence of one data file] → named beside the file and in the README; the code does not derive from it.
