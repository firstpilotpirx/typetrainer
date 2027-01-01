@key_review @slice
Feature: Key review

  Background:
    Given today is Tuesday, 30 June 2026

  Rule: Review of a test

    Scenario: Three kinds of places
      Given the user typed "the house", corrected a wrong "h" in "the" and left a wrong "u" in "house"
      When the review of that test is opened
      Then "h" in "the" is marked as corrected, "u" in "house" as left wrong and every other letter as right

    Scenario: Practice whose text grew
      Given the user typed four lines of practice of mistakes
      When the practice ends and its review is opened
      Then the text of all four lines is shown

  Rule: List of mistakes

    Scenario: Corrected mistake
      Given the user typed "through" with "p" for "o", erased the "p" and typed "ough"
      When the review of that test is opened
      Then the list shows "through" with "o" typed as "p", one erased letter, and that it was corrected

    Scenario: No mistakes
      Given the user typed a test without a mistake
      When the review of that test is opened
      Then it says that there were no mistakes

  Rule: Numbers of correction

    Scenario: Numbers of one test
      Given the user made 5 mistakes, corrected 4 of them and erased 7 letters
      When the review of that test is opened
      Then it shows 5 mistakes, 4 corrected, 1 left and 7 erased letters
      And the corrections took 0.7 seconds of the 5 minutes

    Scenario: Numbers of a period
      Given the user typed two tests today, one with 5 mistakes and one with 3
      When the list of the tests of the day is shown
      Then it shows 8 mistakes over it

  Rule: List of tests

    Scenario: Old test
      Given the user typed a test three weeks ago
      When the user opens that test in the list of the month
      Then its review is shown

    Scenario: Unfinished test
      Given the user closed the page during a test today
      When the list of the tests of the day is shown
      Then that test is not among them

    Scenario: More tests than fit
      Given the user typed 250 tests in the month
      When the list of the tests of the month is shown
      Then the newest 200 are listed and the list says that there are 250

  Rule: Review after a test

    Scenario: Review cannot be loaded
      Given a finished test and a trainer that cannot read its journal
      When the user opens a review
      Then the trainer answers that the test could not be read
