@word_list @component
Feature: Word list

  Rule: Replaceable list

    Scenario: Own list
      Given the settings name a file with 350 words
      When a new test starts
      Then every word of the test comes from that file

    Scenario Outline: Missing or empty list
      Given the settings name a file that <problem>
      When the user starts the trainer
      Then the start fails and names the file and the setting

      Examples:
        | problem       |
        | is missing    |
        | holds no word |
