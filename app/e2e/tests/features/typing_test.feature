@typing_test @e2e
Feature: Typing test

  Rule: Basic results

    Scenario: Results are the same after a restart
      Given a finished test with its results shown
      When the trainer is started again and the results of that test are asked for
      Then the results are the same
