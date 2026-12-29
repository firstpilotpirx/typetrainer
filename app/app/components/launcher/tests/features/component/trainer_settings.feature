@trainer_settings @component
Feature: Trainer settings

  Rule: Clear errors for wrong settings

    Scenario: Wrong value
      Given the settings file holds a port that is not a valid port
      When the user starts the trainer
      Then the start fails and names the file and the line
      And it names the setting and the allowed values

    Scenario: Unknown setting
      Given the settings file holds a setting the trainer does not know
      When the user starts the trainer
      Then the start fails and names the file and the line
      And it names the unknown setting and the known ones

    Scenario: Unreadable file
      Given the settings file is not valid text of its format
      When the user starts the trainer
      Then the start fails and names the file and the line
