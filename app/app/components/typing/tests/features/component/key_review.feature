@key_review @component
Feature: Key review

  Rule: Review of a test

    Scenario: Test of an older version
      Given a journal with a finished test of the version before practice
      When the trainer starts and the user opens the review of that test
      Then its text and its mistakes are shown like those of a new test
