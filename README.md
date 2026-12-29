# typetrainer

A local touch-typing trainer that finds your weak letters, letter combinations and words, and builds practice from
real English words.

It runs on your own computer: one program serves the page in the browser and keeps every result in plain files on
your disk. No account, no cloud.

**Status:** version 0.3 gives the normal test, practice of what you choose, their results and the full record of keys.
Weak spots and progress over time come next; the requirements are in
[docs/product/requirements.md](docs/product/requirements.md), the planned work in `openspec/changes/`.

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

### Practice

Practice in the menu trains one thing at a time:

| What | Groups |
| --- | --- |
| Letters | all, top row, home row, bottom row, left hand, right hand |
| Combinations | the 12 most frequent ones of 2, 3, 4 or 5 letters in the word list |
| Words | all, short (up to 4 letters), medium (5 to 7), long (8 and more) |
| Numbers | all, left hand (1 to 5), right hand (6 to 0) |
| Symbols | all, punctuation, brackets, signs |

A click on single letters, combinations, digits or symbols trains only those. Letters, combinations and symbols begin
with a short warm-up, then come real words that hold them. Capitals makes about every third word begin with a capital
letter. Rows and hands are those of a US keyboard. The words of practice do not count as recent words of normal tests.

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

### Journal

Every key press and release inside a test is added to `~/.local/share/typetrainer/journal.jsonl`, one JSON object per
line; a practice is marked there with what was trained. The file only grows, only you can read it, and nothing leaves
your computer.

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

The built-in 5000 words come from [SCOWL](http://wordlist.aspell.net/) through the npm package `wordlist-english`
1.2.1. Its copyright text is in
[SCOWL-COPYRIGHT.txt](app/app/components/typing/words/SCOWL-COPYRIGHT.txt), how the list was made in
[SOURCE.md](app/app/components/typing/words/SOURCE.md). The page brings the font JetBrains Mono under the
[SIL Open Font License](frontend/frontend/public/licenses/jetbrains-mono-ofl.txt).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you,
as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
