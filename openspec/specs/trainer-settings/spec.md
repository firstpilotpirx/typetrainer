# trainer-settings Specification

## Purpose

Let the user change how the trainer runs through one text file outside the repository, with errors that say what to
fix.

## Requirements

### Requirement: Settings file outside the repository

The trainer SHALL read its settings from one text file in the user's settings folder. Without the file it SHALL use
its defaults and SHALL NOT create the file.

#### Scenario: No file

- **GIVEN** no settings file exists
- **WHEN** the user starts the trainer
- **THEN** the trainer starts with its default settings
- **AND** no settings file appears

#### Scenario: Changed port

- **GIVEN** the settings file names another port
- **WHEN** the user starts the trainer
- **THEN** the printed link holds that port

#### Scenario: Another file for one start

- **GIVEN** a second settings file
- **WHEN** the user starts the trainer with that file
- **THEN** the trainer uses the settings of the second file only

### Requirement: Clear errors for wrong settings

The trainer SHALL refuse a wrong settings file and name the file, the setting and an allowed value.

#### Scenario: Wrong value

- **GIVEN** the settings file holds a port that is not a valid port
- **WHEN** the user starts the trainer
- **THEN** the start fails and names the file, the setting and the allowed values

#### Scenario: Unknown setting

- **GIVEN** the settings file holds a setting the trainer does not know
- **WHEN** the user starts the trainer
- **THEN** the start fails and names the unknown setting and the known ones

#### Scenario: Unreadable file

- **GIVEN** the settings file is not valid text of its format
- **WHEN** the user starts the trainer
- **THEN** the start fails and names the file and the line

### Requirement: Choices made on the page

The trainer SHALL keep the choices made on the page that outlast a start in a text file of its own beside the journal.
It SHALL NOT write the user's settings file. A missing or damaged file SHALL mean the normal choices, never a failed
start.

#### Scenario: First start

- **GIVEN** no choice was ever made on the page
- **WHEN** the user opens the page
- **THEN** Enter at the end of a line is off
- **AND** no file of page choices appears

#### Scenario: Changed on the page

- **GIVEN** the user has a settings file
- **WHEN** the user turns Enter at the end of a line on
- **THEN** the choice stands in the file beside the journal
- **AND** the settings file is unchanged

#### Scenario: File of page choices is damaged

- **GIVEN** the file of page choices is no valid text of its format
- **WHEN** the user starts the trainer and opens the page
- **THEN** Enter at the end of a line is off and tests work

#### Scenario: Choice cannot be kept

- **GIVEN** the file of page choices cannot be written
- **WHEN** the user turns Enter at the end of a line on
- **THEN** the text needs Enter at the end of each line, though the choice is not kept for the next start

### Requirement: Kept keyboard

The trainer SHALL keep the keyboard and the layout with the other choices made on the page. Changing one choice SHALL
leave the others as they are. A kept value the trainer does not know SHALL count as not chosen.

#### Scenario: One choice leaves the others

- **GIVEN** Enter at the end of a line is on
- **WHEN** the user picks Dactyl 3×5
- **THEN** Enter at the end of a line is still on after a restart

#### Scenario: Choices of an older version

- **GIVEN** the file of page choices was written before keyboards could be chosen
- **WHEN** the user opens Statistics
- **THEN** the keyboard is standard with QWERTY and Enter at the end of a line is as it was

#### Scenario: Unknown keyboard in the file

- **GIVEN** the file of page choices names a keyboard the trainer does not know
- **WHEN** the user opens Statistics
- **THEN** the keyboard is standard and the other choices are kept

### Requirement: Kept choice of the keyboard below the text

The trainer SHALL keep, with the other choices made on the page, whether the keyboard is shown in lessons and Repeat, and
whether it is shown in tests. Each SHALL be off until the user turns it on.

#### Scenario: Two separate choices

- **GIVEN** the user turned the keyboard on in a lesson
- **WHEN** the trainer is started again
- **THEN** the keyboard is on for lessons and off for tests
- **AND** the other choices are as they were

#### Scenario: Choices from before this one

- **GIVEN** the file of page choices was written before the keyboard could be shown below the text
- **WHEN** the user opens the page
- **THEN** the keyboard is off for lessons and for tests and the other choices are kept

#### Scenario: New keyboard kept

- **GIVEN** the user picked the Totem
- **WHEN** the trainer is started again
- **THEN** the keyboard is the Totem
