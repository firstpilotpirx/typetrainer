# The word list

`words.txt` holds 15,000 English words, one per line in alphabetical order, each with a tab and its frequency: how many
times it stands in a billion words of real text.

13,500 of them are frequent words, 1,500 are terms of IT, programming and engineering.

| Source | Version | Taken from it | Licence |
| --- | --- | --- | --- |
| [wordfreq](https://github.com/rspeer/wordfreq) by Robyn Speer | data up to 2021, `large_en` | the frequent words and every frequency | CC BY-SA 4.0 |
| [CSpell software terms](https://www.npmjs.com/package/@cspell/dict-software-terms) by Street Side Software | 5.4.16 | terms of IT and programming | MIT |
| [Wiktionary](https://en.wiktionary.org/) by its authors | 2 January 2027 | terms of the categories engineering, mechanical engineering, electrical engineering, electronics, computing, programming, software engineering and networking | CC BY-SA 4.0 |

- **Licence of `words.txt`:** [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/), as its sources ask. It
  covers this file only, not the code of the program. `NOTICES.txt` holds the credits the sources ask to pass on.
- **Changes:** only words of the letters a to z with 2 to 14 letters and the word "a" are kept. Names of people and of
  most places, abbreviations that are seldom typed, British spellings with a common American one and every word of
  `blocked-words.txt` (offensive words, and names and British spellings found later) are left out. Some basic terms of
  engineering were picked by hand from wordfreq. The terms are the most frequent ones that are not among the frequent
  words.
- **Upkeep:** the file is edited by hand. Nothing is downloaded when the program is built or run.
