# The word list

`words.txt` holds 5000 frequent English words, one per line, in alphabetical order.

- **Source:** SCOWL (Spell Checker Oriented Word Lists), American spelling, sizes 10 and 20, by Kevin Atkinson and
  others, taken from the npm package `wordlist-english` 1.2.1.
- **Licence:** `SCOWL-COPYRIGHT.txt`, SCOWL's own copyright text. It allows copies and changes when the text stays
  with them.
- **Changes:** only words of the letters a to z with 2 to 12 letters and the word "a" are kept; the words of
  `blocked-words.txt` (offensive words, and a few entries that are hardly words) are removed. All of size 10 is in
  the list; words of size 20, picked evenly over the alphabet, fill it up to 5000.

`scripts/make-word-list.sh` makes the list again. Nothing is downloaded when the program is built or run.
