# typetrainer

A local touch-typing trainer that finds your weak letters, letter combinations and words, and builds practice from
real English words.

It runs on your own computer: one program serves the page in the browser and keeps every result in plain files on
your disk. No account, no cloud.

**Status:** version 0.14 runs all the time if you want it, on macOS, and gives the normal test, courses of lessons for
letters, combinations, words, numbers and symbols with what you passed, the repetition of your mistakes, both step by
step from keys to words, each wrong letter in sight below the right one, Enter at the end of a line if you want it, the
results with your weak spots, the review of every typed test, the statistics over time and how your weak spots get
learned, on the page and for an agent, your letters on a picture of your keyboard, and the full record of keys. The
requirements are in [docs/product/requirements.md](docs/product/requirements.md), the planned work in
`openspec/changes/`.

## Install

You need Rust (the version in `rust-toolchain.toml` installs itself), Node.js 26.13.0, pnpm 12.21.0 and
[just](https://github.com/casey/just). They build the program; it needs none of them to run.

```bash
just build
mkdir -p ~/.local/bin && cp app/app/target/release/typetrainer ~/.local/bin/
```

Any folder of your `PATH` will do.

## Run (production)

```bash
typetrainer serve
```

It prints the link of the page, <http://127.0.0.1:4747>, and runs until Ctrl+C. A second start prints the link of the
trainer that already runs. In the page the clock starts with the first letter; Tab gives a new text, Esc ends the test.
A test lasts 30 seconds, 1 to 5 minutes, or any whole number of seconds from 10 to 300 entered under Custom.

While a mistake stands in the text, the letter you typed is shown small below the expected one: ␣ for a space, ↵ for
Enter. It goes when you remove the mistake with Backspace.

Enter at the end of a line, the switch under the text, makes each line end with ↵: there you press Enter, and a space is
a mistake. It works in tests, in lessons and in Repeat and stays as you set it for the next start.

### Permanent run

On macOS the trainer can run all the time, so its link always opens, without a terminal:

```bash
typetrainer service on                             # start it now, after every login and after a crash
typetrainer service status                         # its version, its link and the last failed update
typetrainer service off                            # stop it; the journal and the settings stay
```

It runs a copy of the program with your usual settings, in `~/.local/share/typetrainer/service/`, beside what the
trainer prints, `log.txt`; `off` deletes that folder. So a build or another checkout never touches the running trainer.
macOS tells you once that a background item was added. Stop a trainer you started by hand before `on`.

Run `typetrainer service on` again after a change of `config.yaml`, or to take over the program you just built.

A release made on this computer with `just release` moves the permanent run to the new version by itself, at the same
link, after the end of a test under way; it waits at most 10 minutes. A version that does not start is taken back, and
`status` tells why.

An open page loads the new version by itself and stays at the same place with your choices. It waits for the end of a
test, and for results until you leave them or touch nothing for a minute. Load a page opened with version 0.11 or older
again once yourself.

### Courses

Courses in the menu leads you through everything there is to learn, in short lessons:

| Course | Lessons |
| --- | --- |
| Letters | one for each letter, by home, top and bottom row; a mix of each row, of each hand and of all letters |
| N-grams | the 48 most frequent 2-grams, 3-grams, 4-grams and 5-grams (pieces of 2 to 5 letters) in real text; a mix of each |
| Words | short (up to 4 letters), medium (5 to 7), long (8 and more) |
| Numbers | one for each digit; a mix of the left hand (1 to 5), of the right hand (6 to 0) and of all digits |
| Symbols | one for each symbol; a mix of punctuation, of brackets, of signs and of all symbols |

Every lesson is open at any time. Each shows whether it is new, how far you came, whether it is passed, or whether you
should repeat it: it is passed and goes wrong again. A mix and a lesson of words are only new or passed. Continue starts
the first lesson that is not passed. Pick several takes single letters, combinations, digits or symbols together; they
take turns, line by line. Capitals makes about every third word of the steps Words and Mixed begin with a capital
letter.

Above the lessons of letters you choose your layout: QWERTY, Colemak, Colemak-DH or Dvorak. The rows, the hands and the
order of the lessons follow it, and so does what you passed: a letter passed in QWERTY is new in Dvorak. Letters typed
with a version before 0.14 count for QWERTY. All other courses are the same in every layout. It is the same choice as
that of the [keyboard](#keyboard) picture, and it does not change what your computer types.

A lesson goes through four steps:

| Step | A letter | A combination | A word | A digit | A symbol |
| --- | --- | --- | --- | --- | --- |
| Keys | groups with the letter you mix it up with | with its letters turned round | pieces of 3 letters | groups with another digit | groups with another symbol, brackets and quotes as pairs |
| N-grams | 2-grams with it | with one more letter | longer pieces | numbers of 2 digits | on short words |
| Words | words with it | words with it | beside words that share a piece with it | longer numbers | on any word |
| Mixed | every other word | every other word | every third word | every other number | every other word |

A line with at least 96 % of its places right at the first try opens the next step, one under 90 % leads a step back. A
mix, and a lesson of words, which takes 6 random words of its length, begins at Mixed. A lesson ends when everything in
it passed the last step, or when you press Esc; there is no length to choose, and the screen shows the time that has
passed, up to one hour. A passed lesson stays passed, also after a restart, and it does not matter where its letter
passed: in a lesson, in Repeat or from the report. The results lead to the next lesson.

### Repeat

Repeat trains your worst mistakes, which the trainer picks itself: 2 letters, 2 combinations and 2 words, or 3 of the one
kind you name. The mistakes take turns, line by line, and each goes through the steps of a lesson. Repeat lasts 5 minutes
until you choose another length. While you type, the screen shows the mistake, its step and the share of the last line;
the results show how far every mistake came. It has small letters only. Without enough samples or without weak spots it
says so.

The words of lessons and of Repeat do not count as recent words of normal tests.

### Weak spots

Under the results of a test stand up to 3 weak letters, combinations, words, and numbers and symbols, each with its
share of right ones and its time, then the letters you mix up. All tests counts the whole journal; This test
lists what was mistyped in the last one.

Over all tests a spot is weak when less than 95 % of its samples are right, over all of them or over the last 3 days you
typed it, or when it takes at least one and a half times the average time of its kind. It is judged from 10 samples for
a letter, 5 for a combination, digit or symbol, and 2 for a word. A corrected mistake still counts. A mistyped spot
leaves the list once 98 % of it is right over the last 3 days you typed it.

A click on a spot starts its lesson; Practise weak spots repeats the listed combinations by the same steps for 5 minutes,
or the letters, words, symbols or numbers when there is none.

### Review of a test

What you typed, beside the results of a test, a lesson or Repeat, shows its text with every mistake: blue where you
corrected it, red where you left it wrong. Under the text stands each mistake with its word, what was needed, what you
typed, how many letters you erased for it and how it ended. Several wrong letters in a row are one mistake. Over the
text stand the mistakes, those corrected and left wrong, the erased letters and the time the corrections took, without
pauses of more than 2 seconds.

### Statistics

Statistics in the menu has three views of the same period: Typing, Weak spots and History. The period is a day (today),
a week (the last 7 days), a month (the last 30 days), a year (this month and the 11 before it) or all time.

Typing shows speed, accuracy and consistency: the averages of the tests, a long test counting more than a short one,
each with its difference to the period before; a click on one of them draws its progress.

Three tables list the letters, the combinations of 2 to 5 letters and the words of the period with their share of right
ones and their speed, the worst first; a click on the head of a column sorts by it. They need as many samples as a weak
spot. A click on a letter, combination or word shows its own numbers and progress; Show everything goes back.

Weak spots shows whether the weak ones get learned: for letters, combinations and words how many are weak now, how many
were learned in the period and how many are new, and the line of the number of weak ones. The table lists every one that
was weak at the end of a day of the period, or when it began, with its share of right ones then and now: then is the
share that made it weak, now that of the last 3 days you typed it. A click on one draws its own line.

History lists the tests of the period, the newest first, with their mistakes and how many were left wrong, and the
numbers of correction of them all. A click on a test opens its review, also of one typed long ago. A table of the weak
spots or of the tests shows up to 200 rows and tells how many there are.

Normal tests and practice, which is every lesson and Repeat, are not mixed in Typing and History: practice is harder. The
switch on the right shows one or the other. Only Weak spots counts both together, since practice is where the weak ones
are learned.

### Keyboard

Statistics and the report after a test show your letters on a picture of your keyboard: the redder a key, the weaker the
letter. By accuracy a key is plain from 98 % of right ones on and fully red from 86 % down; Speed measures each letter
against the average of the shown ones, fully red from half of it down. A letter with too few samples has no number.

Choose your keyboard and QWERTY, Colemak, Colemak-DH or Dvorak:

| Group | Keyboards |
| --- | --- |
| Standard | the usual one, with its row of digits |
| Dactyl | 3×5, 3×6, 4×6 |
| Split | Totem, Corne 3×5 and 3×6, Ferris Sweep, Lily58, Sofle, Kyria, ErgoDox, Moonlander |
| Ortholinear | Planck |

Both stay for the next start. They change no number, since the trainer knows the letters you type, not the keys; the
layout also arranges the course of letters. On a split keyboard space, Enter, Shift and the signs beside the letters
stand at their usual places; yours may be programmed another way.

The switch Keyboard under the text shows the same picture, without numbers, while you type. It is off at first and works
at any time. Lessons and Repeat share one choice, tests have their own, and both stay for the next start. The next key is
blue, with Shift where it is needed; a key you hold is green, a wrong one red. The mark follows the letter that arrives:
when your computer types another layout than the chosen one, another key than the one you pressed is marked. A sign
without a key on the chosen keyboard is named below the picture. Before the first letter you can choose the keyboard and
the layout there too; a lesson or Repeat with letters then begins anew in that layout.

A click on a letter shows its progress in Statistics and starts its lesson after a test. After a test the picture
covers the same tests as the weak spots; for This test it shows every letter typed in it.

### Statistics for an agent

```bash
typetrainer stats                                  # the last 30 days, the 20 worst rows of each table
typetrainer stats --period year --of practice      # day, week, month, year or all; tests or practice
typetrainer stats --what letters --name r          # one of letters, combinations or words
typetrainer stats --view weak --period month       # how the weak spots get learned
typetrainer stats --view tests --period week       # the tests and their corrections
typetrainer stats --rows 0                         # every row
```

The command prints the numbers of the page as one line of JSON. It needs no running trainer and changes no file.
`--config <file>` names a settings file, as for `serve`.

[skills/typetrainer/SKILL.md](skills/typetrainer/SKILL.md) tells an agent how to open the trainer and how to answer
"how is my typing going?". Copy the folder `skills/typetrainer` to where your agent looks for skills; for Claude Code:

```bash
mkdir -p ~/.claude/skills && cp -r skills/typetrainer ~/.claude/skills/
```

### Settings

Settings are read from `~/.config/typetrainer/config.yaml`; without the file the defaults below are used.
`typetrainer serve --config <file>` reads another file for one start.

```yaml
port: 4747
network: false                              # true lets devices of the local network open the page
journal_folder: ~/.local/share/typetrainer
words_file: ~/words.txt                     # your own list, one word per line; left out, the built-in list is used
```

With `network: true` anyone in the same network can open the page and type tests into your journal.

What you choose on the page for later starts is kept in `page-settings.yaml` in the journal's folder. The trainer writes
that file itself and never changes your `config.yaml`; without it the page begins with its normal choices. A version
before 0.15 does not read the choices a newer one wrote and begins with its normal ones.

### Journal

Every key press and release inside a test is added to `~/.local/share/typetrainer/journal.jsonl`, one JSON object per
line; a lesson or Repeat is marked there with what was trained. The file only grows, only you can read it, and nothing
leaves your computer.

A version before 0.14 skips the lessons of letters in the journal, and what you typed in Repeat with a letter in it; one
before 0.11 skips every lesson, one before 0.8 all of Repeat too. It says how many lines it skipped and loses nothing. A
version before 0.14 takes the layout Dvorak as not chosen.

## Run (dev)

```bash
just build && app/app/target/release/typetrainer serve --config <file>
```

Name a settings file with another `port` and `journal_folder`, so that trying things out stays apart from your own
journal.

## Test

```bash
just test                                          # unit, integration, slice and component tests of the program
just e2e                                           # the built program from outside
just page-test                                     # unit tests of the page
just page-e2e                                      # the page in a browser, on the built program
just check                                         # every check; the same as ./scripts/qa.sh
./scripts/qa.sh --fix                              # format and fix what can be fixed, then every check
./scripts/qa.sh --clean                            # every check on a fresh build
```

`just check` names each missing tool with its install command. Its `page design` stage needs macOS and the `kit`
program of the maintainer.

## Word list

The built-in list holds 15,000 words: 13,500 frequent English words and 1,500 terms of IT, programming and engineering,
each with how often it stands in real text. They come from [wordfreq](https://github.com/rspeer/wordfreq), the software
terms of [CSpell](https://www.npmjs.com/package/@cspell/dict-software-terms) and
[Wiktionary](https://en.wiktionary.org/); [SOURCE.md](app/app/components/typing/words/SOURCE.md) tells what was taken
from each. In your own list every word counts the same.

The list file `words.txt` has a licence of its own, [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/); the
credits are in [NOTICES.txt](app/app/components/typing/words/NOTICES.txt). It does not cover the code.

The page brings the font JetBrains Mono under the [SIL Open Font License](frontend/frontend/public/licenses/jetbrains-mono-ofl.txt).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you,
as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
