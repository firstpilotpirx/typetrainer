@mistake_practice @slice
Feature: Mistake practice

  Rule: Trained mistakes

    Scenario: All kinds
      Given the user has three weak letters, three weak combinations and three weak words
      When the user opens My mistakes
      Then the 2 worst of each are shown with their shares, the worse one first

    Scenario: One kind
      Given the user has four weak letters
      When the user names letters
      Then the 3 worst letters are shown

    Scenario: Overlapping combinations
      Given the worst combinations are "robab", "roba" and "ght"
      When the user opens My mistakes
      Then "robab" and "ght" are shown

  Rule: Nothing to train

    Scenario: No samples yet
      Given the user has typed nothing yet
      When the user opens My mistakes
      Then the trainer says that there are too few samples of every mistake
      And practice cannot be started

    Scenario: No mistakes now
      Given the user typed every letter often and nearly always right
      When the user names letters
      Then the trainer says that there is no weak spot now
      And practice cannot be started

  Rule: Steps of letters and combinations

    Scenario: Steps of a letter
      Given the user often types "n" for "b"
      When practice of "b" goes through its steps
      Then the lines hold groups of only "b" and "n", then combinations with "b", then words with "b"
      And in the line of the last step every other word holds "b"

    Scenario: Steps of a combination
      Given the trained mistake is "ob"
      When its practice goes through its steps
      Then the lines hold "ob" and "bo", then combinations of 3 letters with "ob", then words with "ob"
      And in the line of the last step every other word holds "ob"

  Rule: Steps of words

    Scenario: Steps of a word
      Given the trained mistake is "probably"
      When its practice goes through its steps
      Then the lines hold its pieces of 3 letters, then longer pieces, then the word beside words that share a piece
      And in the line of the last step every third word is "probably"

  Rule: Steps of digits and symbols

    Scenario: Steps of a digit
      Given the trained mistake is "7"
      When its practice goes through its steps
      Then every line holds only digits, each group or number of the first three steps with a "7"

    Scenario: Steps of a symbol
      Given the trained mistake is "{"
      When its practice goes through its steps
      Then the first line holds only symbols and the later ones words inside a pair of braces

  Rule: Share of a line

    Scenario: Corrected letter
      Given the user typed two wrong letters, far apart, in a line of 40 and corrected both
      When the next line of that mistake is made
      Then the step stays, because the corrected letters were not right at the first try

    Scenario: Skipped letter
      Given five letters in a row were wrong in a line of 40 and the user went back
      When the next line of that mistake is made
      Then it is of the next step, because the row counts as one mistake

  Rule: The line decides

    Scenario Outline: <line>
      Given the line of the step "<typed>" of "b" was typed with <share> % right
      When the next line of that mistake is made
      Then it is another line, of the step "<next>"

      Examples:
        | line              | typed | share | next         |
        | Line typed well   | keys  | 97    | combinations |
        | Line typed badly  | words | 85    | combinations |
        | Line typed fairly | words | 93    | words        |

  Rule: Mistakes take turns

    Scenario: Turns
      Given the trained mistakes are "b", "r", "ob" and "probably"
      When practice starts and its first line ends
      Then the first four lines are of "b", "ob", "probably" and "r"

    Scenario: Passed mistake
      Given "b" and "ob" are trained and "b" has passed all steps
      When the next lines are made
      Then all of them are of "ob"

    Scenario: All passed before the end
      Given every trained mistake has passed and time is left
      When the next lines are made
      Then they are of the step "mixed", the mistakes in turn

  Rule: Endless text

    Scenario: Lines ahead
      Given the user types the third line
      When the line ends
      Then the fourth line is typed at once and a sixth one follows it

  Rule: Results of the steps

    Scenario: Passed and stopped
      Given "b" passed all steps and "ght" got a first line of 85 % and a last one of 93 % in the step "words"
      When the time is over
      Then the results show "b" as passed and "ght" as stopped at "words", each from its first to its last share

    Scenario: Mistake without a finished line
      Given the user stopped before the first line of "through" was finished
      When the results are shown
      Then "through" is not among the trained mistakes

    Scenario: Practise again
      Given the results of My mistakes are shown and "b" is no longer among the worst
      When the user practises again
      Then the mistakes are picked anew and "b" is not among them
