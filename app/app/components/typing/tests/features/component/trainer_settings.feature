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

  Rule: Kept keyboard

    Scenario: One choice leaves the others
      Given the user turned Enter at the end of a line on
      When the user picks Dactyl 3×5 and the trainer is started again
      Then Enter at the end of a line is still on
      And the keyboard is Dactyl 3×5 with QWERTY

    Scenario: Choices of an older version
      Given the file of page choices was written before keyboards could be chosen
      When the user opens the page
      Then the keyboard is standard with QWERTY
      And Enter at the end of a line is still on

    Scenario: Unknown keyboard in the file
      Given the file of page choices names a keyboard the trainer does not know
      When the user opens the page
      Then the keyboard is standard with Colemak
      And Enter at the end of a line is still on

  Rule: Kept choice of the keyboard below the text

    Scenario: Two separate choices
      Given the user turned Enter at the end of a line on
      And the user turned the keyboard on in a lesson
      When the trainer is started again and the page is opened
      Then the keyboard is on for lessons and off for tests
      And Enter at the end of a line is still on

    Scenario: Choices from before this one
      Given the file of page choices was written before the keyboard could be shown below the text
      When the user opens the page
      Then the keyboard is off for lessons and off for tests
      And the keyboard is Dactyl 3×5 with Colemak
      And Enter at the end of a line is still on

    Scenario: New keyboard kept
      Given the user picked the Totem
      When the trainer is started again and the page is opened
      Then the keyboard is the Totem
