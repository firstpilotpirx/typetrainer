@trainer_settings @component
Feature: Trainer settings

  Rule: Choices made on the page

    Scenario: First start
      Given the trainer never ran on this computer
      When the user opens the page
      Then Enter at the end of a line is off
      And no file of page choices appears

    Scenario: Changed on the page
      Given the user has a settings file
      When the user turns Enter at the end of a line on
      Then the choice stands in the file beside the journal
      And the settings file is unchanged

    Scenario: File of page choices is damaged
      Given the file of page choices is no valid text of its format
      When the user opens the page
      Then Enter at the end of a line is off
      And tests work
