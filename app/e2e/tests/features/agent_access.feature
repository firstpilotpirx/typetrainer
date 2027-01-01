@agent_access @e2e
Feature: Agent access

  Rule: Statistics command

    Scenario: Statistics without the server
      Given the trainer is not running
      And the journal holds 3 tests of the last 30 days
      When the agent asks for the statistics of the month
      Then the command prints them as JSON and ends without an error

    Scenario: Same numbers as the page
      Given a journal of several months
      And the trainer is running
      When the command and the page are asked for the same period and the same letter
      Then both give the same numbers

    Scenario: No journal yet
      Given the user never typed a test
      When the agent asks for the statistics
      Then the command prints statistics without tests
      And it makes no file

    Scenario: Wrong wish
      Given the trainer is installed
      When the agent asks for a period that does not exist
      Then the command prints on the error output which periods there are
      And it ends with an error

    Scenario Outline: Something cannot be read
      Given the <part> cannot be read
      When the agent asks for the statistics
      Then the command prints the reason on the error output only
      And it ends with an error of the trainer

      Examples:
        | part      |
        | settings  |
        | word list |
        | journal   |

  Rule: Weak spots and corrections by command

    Scenario: Progress of the weak spots
      Given a journal of several months
      And the trainer is running
      When the agent asks for the weak spots of the month
      Then the command prints the same counts and shares as the page shows

    Scenario: Corrections of a period
      Given a journal of several months
      And the trainer is running
      When the agent asks for the tests of the week
      Then the command prints the numbers of correction of the week and its tests, the newest first
      And they are the same as on the page
