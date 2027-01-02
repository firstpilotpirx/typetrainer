@lessons @component
Feature: Lessons

  Rule: What is passed

    Scenario: Passed after a restart
      Given the user passed the lesson of "b" with a journal in a folder
      When the trainer is started again
      Then the lesson of "b" is passed
