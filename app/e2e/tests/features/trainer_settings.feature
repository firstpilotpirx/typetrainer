@trainer_settings @e2e
Feature: Trainer settings

  Rule: Settings file outside the repository

    @serial
    Scenario: No file
      Given no settings file exists
      When the user starts the trainer
      Then the trainer starts with its default settings
      And no settings file appears

    Scenario: Changed port
      Given the settings file names another port
      When the user starts the trainer
      Then the printed link holds that port

    Scenario: Another file for one start
      Given the settings file names another port and another folder for the journal
      And a second settings file names only a port
      When the user starts the trainer with the second file
      Then the trainer uses the settings of the second file only
