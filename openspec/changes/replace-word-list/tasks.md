## 1. Frequencies in the core and the new list

Files: `app/app/components/typing/`, `scripts/make-word-list.sh`, `.editorconfig`
Needs: none

- [ ] 1.1 Red: unit tests of the word list: a word has the frequency it came with, a word without one counts 1, the same word twice, also with other capitals, counts once, an entry with a tab in the user's own file is no word (`just test-one`)
- [ ] 1.2 Green: the frequencies in the word list; the user's own list gives 1 for each word
- [ ] 1.3 Red: unit tests of the ranking: a combination of one frequent word comes before one of two rare words, equal ones stand by the alphabet, a combination twice in a word counts once, equal frequencies give the order by number of words; the longer pieces of a step and the letter for a new letter follow the same order
- [ ] 1.4 Green: the ranking by frequency in all three places
- [ ] 1.5 Red: tests of the built-in list: 15,000 different plain words of 2 to 14 letters and "a", each with a frequency of at least 1, in alphabetical order, no blocked word; the courses from it keep 52 lessons of combinations and each offered combination has words for every step; slice scenarios "Words of today and terms", "Groups of combinations" and "Combinations of the user's own list"
- [ ] 1.6 Green: the new `words/words.txt` read with its frequencies, the longer `words/blocked-words.txt`, `words/SOURCE.md` and `words/NOTICES.txt`; delete `words/SCOWL-COPYRIGHT.txt` and `scripts/make-word-list.sh` and what names them
- [ ] 1.7 Commit the group

## 2. Version and documents

Files: `README.md`, `docs/product/requirements.md`, `app/app/Cargo.toml`, `app/app/Cargo.lock`, `api/`, `frontend/frontend/schemas/`, `frontend/frontend/src/shared/api/`
Needs: 1

- [ ] 2.1 `README.md`: the word list section with the new sources and the licence of the list, the row of combinations; `docs/product/requirements.md`: about 15,000 words with terms
- [ ] 2.2 Version 0.13.0 in `app/app/Cargo.toml` and the lock file; run the commands of `api-chain.tsv` (`kit version-check replace-word-list`)
- [ ] 2.3 Commit the group

Manual checks by the user: none.
