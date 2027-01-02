@key_journal @component
Feature: Key journal

  Rule: Every key is recorded

    Scenario: Finished test
      Given the user typed letters, a mistake and its correction in a test
      When the test ends
      Then the journal holds each press and release in the order typed
      And the mistake stays in it beside its correction

  Rule: Journal only grows

    Scenario: Restart
      Given a journal with a finished test
      When the trainer is started again and another test is typed
      Then the journal still holds the first test unchanged, followed by the second

  Rule: Nothing typed is lost

    Scenario Outline: Trainer stops for a moment
      Given the user is typing a test
      When the trainer stops and starts again <moment> before the test ends
      Then the journal holds every key of the test once

      Examples:
        | moment                       |
        | with the first keys unsaved  |
        | with the first keys saved    |

    Scenario: Broken last line
      Given the journal ends with a line cut in the middle
      When the trainer is started again and another test is typed
      Then the trainer still knows the results of both tests
      And every whole line stays readable

    Scenario: Journal cannot be written
      Given the journal's folder cannot be written
      When the user starts the trainer
      Then the start fails and names the folder and the setting

  Rule: Practice is told apart

    Scenario: Recorded practice
      Given the user chose the letters "r" and "b"
      When the user types in it
      Then the journal names that test practice of the letters "r" and "b"

    Scenario: Recorded practice by mistakes
      Given the trainer picked "r" and "b" for practice of letters by mistakes
      When the user types in it
      Then the journal names that test practice by mistakes of the letters "r" and "b"

    Scenario: Trainer started again before practice is typed
      Given practice by mistakes of "r" and "b" is shown and the trainer is started again
      When the user types in it
      Then the journal still names "r" and "b" as trained

    Scenario: Journal of an older version
      Given a journal with a finished test of the version before practice
      When the trainer starts and the results of that test are asked for
      Then the results are the same as before

  Rule: Enter in the journal

    Scenario: Recorded Enter
      Given Enter at the end of a line is on
      When the user types a line and presses Enter
      Then the journal holds Enter as expected and as typed at the end of that line

    Scenario: Enter is no weak spot
      Given the user often pressed the space bar where Enter was needed
      When the report is shown
      Then Enter typed as a space is among the mixed up letters
      And Enter is not among the numbers and symbols

  Rule: Lines of a growing text

    Scenario: Recorded lines
      Given the user typed four lines of practice of mistakes with a journal in a folder
      When the practice ends
      Then the journal names the mistake and the step of each line and holds the keys of all four

    Scenario: Counted after a restart
      Given a journal with a finished practice of mistakes
      When the trainer is started again
      Then its results, its trained mistakes and its samples are the same as before

    Scenario: Recorded lesson
      Given the user started the mix of the home row with a journal in a folder
      When the user types in it
      Then the journal names that practice a lesson and the mix of the home row

    Scenario: Recorded layout
      Given the layout is Colemak
      And the user started the lesson of "t" with a journal in a folder
      When the user types in it
      Then the journal names Colemak with that lesson
