@key_journal @e2e
Feature: Key journal

  Rule: Journal only grows

    Scenario: Other place
      Given the settings name another folder for the journal
      When a test is typed
      Then the journal is written in that folder
