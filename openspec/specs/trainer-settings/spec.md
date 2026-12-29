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
