# word-list Specification

## Purpose

Build tests from real frequent English words that vary from test to test, and let the user bring another list.

## Requirements

### Requirement: Real frequent words

The trainer SHALL come with 15,000 English words of the letters a to z: 13,500 that are frequent in real text, and 1,500
terms of IT, programming and engineering. It SHALL know how often each of them stands in real text. Every word SHALL
come from a named source with a licence that allows a public repository. Offensive words and names of people SHALL be
left out.

#### Scenario: Built-in words

- **GIVEN** the settings name no word list
- **WHEN** the user starts a test
- **THEN** every word of the test is in the built-in list

#### Scenario: Words of today and terms

- **GIVEN** the settings name no word list
- **WHEN** the user starts a lesson of the words "internet", "compiler" and "torque"
- **THEN** the lesson trains these three words

### Requirement: Varied words

A test SHALL hold random words, SHALL NOT repeat a word while the list holds enough words, and SHALL avoid the words
typed in the last 10 tests while enough others are available.

#### Scenario: Recent words are avoided

- **GIVEN** the user typed some words in the last 10 tests
- **WHEN** a new test starts
- **THEN** none of these words is in it

#### Scenario: Too few other words

- **GIVEN** a word list so short that a new test cannot avoid the recent words
- **WHEN** a new test starts
- **THEN** the test starts and uses every other word before it repeats one

### Requirement: Replaceable list

The settings SHALL be able to name another word list, a text file with one word per line. Each word of it SHALL count as
equally frequent.

#### Scenario: Own list

- **GIVEN** the settings name a file with words
- **WHEN** a new test starts
- **THEN** every word of the test comes from that file

#### Scenario: Missing or empty list

- **GIVEN** the settings name a file that is missing or holds no word
- **WHEN** the user starts the trainer
- **THEN** the start fails and names the file and the setting
