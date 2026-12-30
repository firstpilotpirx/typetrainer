@typing_test @slice
Feature: Typing test

  Rule: Basic results

    Scenario: Speed
      Given a test of 60 seconds
      When the user ends it with 200 right letters and 5 wrong ones in the text
      Then the speed is 40 words per minute

    Scenario: A corrected mistake counts
      Given the user pressed 9 right letters and 1 wrong one
      When the user corrects the wrong one with 1 right press and the test ends
      Then the accuracy is 10 of 11 presses

    Scenario: Even speed
      Given the user typed 3 letters in every second
      When the test ends
      Then the consistency is 100 percent

  Rule: Enter at the end of a line

    Scenario: Results with Enter
      Given Enter at the end of a line is on
      When the user types two lines without a mistake and the test ends
      Then the accuracy is 100 percent
      And the speed counts Enter like a space
