# word-list Specification

## Purpose

Build tests from real frequent English words that vary from test to test, and let the user bring another list.

## Requirements

### Requirement: Real frequent words

The trainer SHALL come with about 5000 frequent English words of the letters a to z. Every word SHALL come from a
named source with a licence that allows a public repository. Offensive words SHALL be left out.

#### Scenario: Built-in words


- **GIVEN** the settings name no word list
- **WHEN** the user starts a test
- **THEN** every word of the test is in the built-in list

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

The settings SHALL be able to name another word list, a text file with one word per line.

#### Scenario: Own list


- **GIVEN** the settings name a file with words
- **WHEN** a new test starts
- **THEN** every word of the test comes from that file

#### Scenario: Missing or empty list


- **GIVEN** the settings name a file that is missing or holds no word
- **WHEN** the user starts the trainer
- **THEN** the start fails and names the file and the setting
