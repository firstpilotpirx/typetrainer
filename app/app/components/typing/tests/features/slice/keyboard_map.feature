@keyboard_map @slice
Feature: Keyboard map

  Rule: Letters on the keyboard

    Scenario: Letter with too few samples
      Given the user typed "q" 3 times and "r" often
      When the report for all tests is shown
      Then the keyboard has a number for "r" and none for "q"

    Scenario: Nothing to show yet
      Given no letter has enough samples
      When the report for all tests is shown
      Then there is no keyboard

  Rule: Keyboard after a test

    Scenario: Same share as the weak spot
      Given "r" is weak and listed with 86 percent, the share of the last 3 days
      When the report for all tests is shown
      Then the key "r" shows 86 percent

    Scenario: Keyboard of this test
      Given the user typed "z" 2 times in this test, once wrong
      When the user switches to this test
      Then the key "z" shows 50 percent
