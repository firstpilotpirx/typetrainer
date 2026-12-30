@trainer_settings @slice
Feature: Trainer settings

  Rule: Choices made on the page

    Scenario: First start
      Given no choice was ever made on the page
      When the user opens the page
      Then Enter at the end of a line is off
      And no file of page choices appears

    Scenario: Choice cannot be kept
      Given the file of page choices cannot be written
      When the user turns Enter at the end of a line on
      Then the page learns that the choice is not kept for the next start
