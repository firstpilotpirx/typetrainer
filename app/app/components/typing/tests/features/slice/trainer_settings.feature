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

  Rule: Kept keyboard

    Scenario: One choice leaves the others
      Given Enter at the end of a line is kept on
      When the user picks Dactyl 3×5
      Then the keyboard is Dactyl 3×5 with QWERTY
      And Enter at the end of a line is still on

  Rule: Kept choice of the keyboard below the text

    Scenario: Two separate choices
      Given Enter at the end of a line is kept on
      When the user turns the keyboard on in a lesson
      Then the keyboard is on for lessons and off for tests
      And Enter at the end of a line is still on
