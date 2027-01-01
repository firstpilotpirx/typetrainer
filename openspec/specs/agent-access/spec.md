# agent-access Specification

## Purpose

Let an agent start the trainer and read the statistics, with the same numbers the user sees on the page.

## Requirements

### Requirement: Statistics command

The trainer SHALL have a command that prints the statistics of a period as JSON, for tests or for practice, as a whole
or for one letter, combination or word. It SHALL work with the server stopped or running, SHALL change no file and
SHALL print a limited number of the worst rows of each table unless asked for more.

#### Scenario: Statistics without the server

- **GIVEN** the trainer is not running and the journal holds tests of the last 30 days
- **WHEN** the agent asks for the statistics of the month
- **THEN** the command prints them as JSON and ends without an error

#### Scenario: Same numbers as the page

- **GIVEN** a journal of several months
- **WHEN** the command and the page are asked for the same period and the same letter
- **THEN** both give the same numbers

#### Scenario: No journal yet

- **GIVEN** the user never typed a test
- **WHEN** the agent asks for the statistics
- **THEN** the command prints statistics without tests and makes no file

#### Scenario: Wrong wish

- **GIVEN** the trainer is installed
- **WHEN** the agent asks for a period that does not exist
- **THEN** the command prints on the error output which periods there are and ends with an error

#### Scenario: Something cannot be read

- **GIVEN** the settings, the word list or the journal cannot be read
- **WHEN** the agent asks for the statistics
- **THEN** the command prints the reason on the error output only and ends with an error

### Requirement: Agent skill

The repository SHALL hold a skill that tells an agent how to open the trainer and how to answer a question about
progress from the statistics command, never from the journal itself.

#### Scenario: Open the trainer

- **GIVEN** an agent with the skill and a trainer that is not running
- **WHEN** the user says "open the trainer"
- **THEN** the agent starts the trainer and opens its page

#### Scenario: Question about progress

- **GIVEN** an agent with the skill and a journal of several months
- **WHEN** the user asks how the typing went this month
- **THEN** the agent answers with the numbers of the statistics command and names what to practise

### Requirement: Weak spots and corrections by command

The statistics command SHALL print, when asked, the progress of the weak spots of a period or its numbers of correction
with its tests, as JSON and with the numbers of the page. The agent skill SHALL tell when to ask for each.

#### Scenario: Progress of the weak spots

- **GIVEN** a journal of several months
- **WHEN** the agent asks for the weak spots of the month
- **THEN** the command prints the same counts and shares as the page shows

#### Scenario: Corrections of a period

- **GIVEN** a journal of several months
- **WHEN** the agent asks for the tests of the week
- **THEN** the command prints the numbers of correction of the week and its tests, the newest first
