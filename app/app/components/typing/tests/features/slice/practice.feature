@practice @slice
Feature: Practice

  Rule: Choice of practice

    Scenario: Group without words
      Given the user's own word list holds no long word
      When the user chooses long words
      Then the trainer says that the list has no such word
      And no practice can be started from that group

  Rule: Groups of letters and words

    Scenario: Long words
      Given the user chose long words
      When practice starts
      Then every word of the text has 8 letters or more

  Rule: Groups of combinations

    Scenario: Groups of combinations
      Given the settings name no word list
      When the user chooses combinations of 2 letters
      Then 12 combinations of 2 letters are shown and the first three are "th", "he" and "in"

    Scenario: Combinations of the user's own list
      Given the user's own word list
      When the user chooses combinations of 4 letters
      Then the 12 combinations of 4 letters held by the most words are shown, the most frequent first

  Rule: Numbers

    Scenario: Numbers of the left hand
      Given the user chose numbers of the left hand
      When practice starts
      Then the text holds only numbers of the digits 1 to 5

  Rule: Symbols

    Scenario: Brackets
      Given the user chose brackets
      When practice starts
      Then the text begins with groups of only brackets
      And every later word stands inside a pair of brackets

  Rule: Warm-up

    Scenario: Combinations of a group
      Given the user chose combinations of 3 letters
      When practice starts
      Then the text begins with combinations of that group
      And every later word holds one of them

  Rule: Words of a practice

    Scenario: Chosen letters
      Given the user chose the letters "r" and "b"
      When practice starts
      Then the text begins with groups of only "r" and "b"
      And every later word holds "r" or "b"

  Rule: Words of a row or a hand

    Scenario: Left hand
      Given the list has at least 100 words of left-hand letters only
      And the user chose the left hand
      When practice starts
      Then every letter of the text belongs to the left hand

    Scenario: Bottom row
      Given the list has no word of bottom-row letters only
      And the user chose the bottom row
      When practice starts
      Then the text begins with groups of only bottom-row letters
      And the later words are those with the largest share of bottom-row letters

  Rule: Capital letters

    Scenario: Capitals on
      Given the user turned capital letters on
      And the user chose words
      When practice starts
      Then about a third of the words begin with a capital letter
      And the others hold none

    Scenario Outline: No capitals for numbers and symbols
      Given the user turned capital letters on
      When the user chooses <group>
      Then no capital letters can be had for them
      And the words of the text hold no capital letter

      Examples:
        | group   |
        | numbers |
        | symbols |

  Rule: Practice by mistakes

    Scenario: Mistakes of a group
      Given the user often mistypes "ent" and "ing" and rarely other combinations of 3 letters
      When the mistakes of the combinations of 3 letters are asked for
      Then "ent" and "ing" are given with their share of right ones, the worse one first

    Scenario: The next text follows new mistakes
      Given the user is in practice of letters by mistakes, and another letter has just become one of the 3 worst
      When the user asks for a new text after the results
      Then the new text trains that letter too

  Rule: Text by mistakes

    Scenario: Words with the mistakes
      Given the user's worst letters are "r" and "b"
      When a text of letters by mistakes is asked for
      Then the text begins with groups of only "r" and "b"
      And half of the later words hold "r" or "b" and the others are ordinary words without them

    Scenario: Numbers with the mistakes
      Given the user's worst digit is "7"
      When a text of numbers by mistakes is asked for
      Then half of the numbers hold "7" beside other digits and the rest are numbers without it

  Rule: Group without mistakes

    Scenario: Too few samples
      Given the user has typed no symbol yet
      When a text of symbols by mistakes is asked for
      Then the trainer says that there are too few samples and advises random practice first
      And no text is made

    Scenario: No mistakes in a group
      Given the user typed the letters of the home row often and nearly always right
      When a text of the home row by mistakes is asked for
      Then the trainer says that this group has no weak spot now
      And no text is made

  Rule: Practice from the report

    Scenario: One spot of the report
      Given the report lists the combination "th"
      When the user starts the lesson of it
      Then the lesson of "th" is shown and its clock waits

    Scenario: All listed spots
      Given the report lists the combinations "th" and "ou"
      When the user asks to practise the weak spots
      Then practice of "th" and "ou" is shown and its clock waits

    Scenario: Steps from the report
      Given the user started the lesson of the letter "b" from the report
      When the user types its first line well
      Then a later line is of the step "combinations" of "b"

  Rule: Practice runs like a test

    Scenario: Practice leaves tests alone
      Given the user practised some words
      When a normal test starts
      Then these words may be in it
