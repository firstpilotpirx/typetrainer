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
      Given the user opens practice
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

  Rule: Practice runs like a test

    Scenario: Practice leaves tests alone
      Given the user practised some words
      When a normal test starts
      Then these words may be in it
