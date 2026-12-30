@typing_test @component
Feature: Typing test

  Rule: The way a line ends is kept

    Scenario: Kept after a restart
      Given the user turned Enter at the end of a line on
      When the trainer is started again and the page is opened
      Then Enter at the end of a line is still on
