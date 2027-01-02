## 1. Frequencies in the core and the new list

Files: `app/app/components/typing/`, `scripts/make-word-list.sh`, `.editorconfig`
Needs: none

- [x] 1.1 Red: unit tests of the word list: a word has the frequency it came with, a word without one counts 1, the same word twice, also with other capitals, counts once, an entry with a tab in the user's own file is no word (`just test-one`)
- [x] 1.2 Green: the frequencies in the word list; the user's own list gives 1 for each word
- [x] 1.3 Red: unit tests of the ranking: a combination of one frequent word comes before one of two rare words, equal ones stand by the alphabet, a combination twice in a word counts once, equal frequencies give the order by number of words; the longer pieces of a step and the letter for a new letter follow the same order
- [x] 1.4 Green: the ranking by frequency in all three places
- [x] 1.5 Red: tests of the built-in list: 15,000 different plain words of 2 to 14 letters and "a", each with a frequency of at least 1, in alphabetical order, no blocked word; the courses from it keep 52 lessons of combinations and each offered combination has words for every step; slice scenarios "Words of today and terms", "Groups of combinations" and "Combinations of the user's own list"
- [x] 1.6 Green: the new `words/words.txt` read with its frequencies, the longer `words/blocked-words.txt`, `words/SOURCE.md` and `words/NOTICES.txt`; delete `words/SCOWL-COPYRIGHT.txt` and `scripts/make-word-list.sh` and what names them
- [x] 1.7 Commit the group

## 2. Documents

Files: `README.md`, `docs/product/requirements.md`
Needs: 1

- [x] 2.1 `README.md`: the word list section with the new sources and the licence of the list, the row of combinations; `docs/product/requirements.md`: about 15,000 words with terms
- [x] 2.2 Commit the group

## 3. More combinations and the version

Files: `app/app/components/typing/`, `app/e2e/`, `frontend/`, `README.md`, `docs/product/requirements.md`, `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/`
Needs: 1, 2

- [x] 3.1 Red: 48 combinations of each length are offered, in "Groups of combinations", "Combinations of the user's own list" and "Course of combinations" (4 parts of 48 lessons and a mix, 196 in all); each offered one has words for every step; the longer pieces of a step stay at most 12
- [x] 3.2 Green: the number offered is 48 for the groups and 12 for the pieces of a step; change the tests that expect 12 or 52
- [x] 3.3 `README.md`: the row of combinations says 48
- [x] 3.4 Version 0.13.0 in `app/app/Cargo.toml` and the lock file; run the commands of `api-chain.tsv` (`kit version-check replace-word-list`)
- [x] 3.5 Commit the group
- [x] 3.6 The end-to-end scenario "No file" also passes while the permanent run of this computer holds the default port

Manual checks by the user: none.
