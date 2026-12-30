@weak_spots @component
Feature: Weak spots

  Rule: Report after a test

    Scenario: Report after a restart
      Given a finished test with its report shown
      When the trainer is started again and the report is asked for
      Then it is the same, for all tests and for this test
