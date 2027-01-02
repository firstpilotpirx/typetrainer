@lessons @slice
Feature: Lessons

  Rule: Courses

    Scenario: Course of letters
      Given the layout is QWERTY
      When the user opens the course of letters
      Then the parts are the home row, the top row, the bottom row and all rows together
      And the home row holds "f j d k s a l g h" and begins with "f" and "j"
      And each of the 26 letters has one lesson

    Scenario: Course of combinations
      Given the user has typed nothing yet
      When the user opens the course of combinations
      Then the 48 most frequent combinations of 2, of 3, of 4 and of 5 letters have a lesson each

    Scenario: Passed lessons of a course
      Given the user passed the lessons of "f" and "j"
      When the user opens the course of letters
      Then the course shows 2 passed lessons of 32

  Rule: Layout of the letters

    Scenario: Colemak picked
      Given the course of letters is open in QWERTY
      When the user picks Colemak
      Then the home row holds "t n s e r i a o d h" and begins with "t" and "n"
      And the top row holds "q w f p g j l u y" and the bottom row "z x c v b k m"

    Scenario: Colemak-DH picked
      Given the course of letters is open in QWERTY
      When the user picks Colemak-DH
      Then the home row holds "a r s t g m n e i o" and begins with "t" and "n"

    Scenario: Dvorak picked
      Given the course of letters is open in QWERTY
      When the user picks Dvorak
      Then the home row holds "a o e u i d h t n s" and begins with "u" and "h"
      And the top row holds "p y f g c r l" and the bottom row "q j k x b m w v z"

    Scenario: Hands of Dvorak
      Given the layout is Dvorak
      When the user starts the mix of the left hand
      Then it trains the letters "p y a o e u i q j k x" only

  Rule: Lessons the words allow

    Scenario: Letter in no word
      Given the user's own word list holds no word with "q"
      When the user opens the course of letters
      Then there is no lesson of "q"

    Scenario: No long words
      Given the user's own word list holds no long word
      When the user opens the course of words
      Then there is no lesson of "long"

  Rule: Lesson of one item

    Scenario: Lesson of a letter
      Given the user has typed nothing yet
      When the user starts the lesson of "b"
      Then the first line holds groups of "b" and another letter and is of the step "keys"

    Scenario: Line typed well in a lesson
      Given the user typed the first line of the lesson of "th" well
      When the next line of that mistake is made
      Then the last line is of the step "combinations" of "th"

  Rule: End of a lesson

    Scenario: Last step passed
      Given the user types a line of the step "mixed" in the lesson of "b"
      When the user types the line well to its end
      Then the lesson is over and its results show "b" as passed

    Scenario: Stopped lesson
      Given the user is at the step "words" of the lesson of "b"
      When the user stops the lesson
      Then its results show "b" as stopped at "words"
      And the lesson of "b" is not passed

  Rule: Mixes

    Scenario: Mix of the home row
      Given the layout is QWERTY
      And the user started the mix of the home row
      When the user types a line of every letter of it
      Then each line trains another letter of the home row at the step "mixed"
      And its words hold letters of the home row only, where the list has such words

    Scenario: Mix of the home row of Colemak
      Given the layout is Colemak
      And the user started the mix of the home row
      When the user types a line of every letter of it
      Then each line trains another one of the letters "a r s t d h n e i o"

    Scenario: Mix passed
      Given the user typed a line of every letter of the home row but "a" well in its mix
      When the user types the line of "a" well
      Then the mix is over and passed
      And the lessons of the single letters stay new

  Rule: Lessons of words

    Scenario: Long words
      Given the user started the lesson of long words
      When the user types a line of each of its words
      Then every word of the lesson has 8 letters or more
      And every third word of a line is the trained one

  Rule: Several lessons together

    Scenario: Two letters together
      Given the user has typed nothing yet
      When the user starts the lessons of "r" and "b" together
      Then the first line trains "r" and the second one "b", both at the step "keys"

    Scenario: One of two passed
      Given the user types the lessons of "r" and "b" together and "r" has passed
      When the user stops the lesson
      Then the lesson of "r" is passed
      And the lesson of "b" is not passed

  Rule: What is passed

    Scenario: Passed in Repeat
      Given the layout is Colemak
      And "b" passed all steps in Repeat
      When the user opens the course of letters
      Then the lesson of "b" is passed in Colemak and new in QWERTY

    Scenario: Passed lesson typed again badly
      Given the user passed the lesson of "b"
      When the user types it again and stops at "keys"
      Then the lesson of "b" is passed

    Scenario: Passed in one layout
      Given the user passed the lesson of "t" in QWERTY
      When the user picks Colemak
      Then the lesson of "t" is new
      And it is passed again once QWERTY is picked

    Scenario: Combination in another layout
      Given the user passed the lesson of "th" in QWERTY
      When the user picks Dvorak and opens the course of combinations
      Then the lesson of "th" is passed

  Rule: State of a lesson

    Scenario: Begun lesson
      Given the user stopped the lesson of "a" at the step "words" and never passed it
      When the user opens the course of letters
      Then the lesson of "a" shows the step "words"

    Scenario: Passed lesson goes wrong again
      Given the lesson of "d" is passed and "d" is weak by mistakes now
      When the user opens the course of letters
      Then the lesson of "d" is marked to repeat
      And the course shows 1 passed lessons of 32

  Rule: Next lesson

    Scenario: Continue
      Given the user passed the lessons of "f" and "j"
      When the user opens the course of letters
      Then the third lesson is offered as the next one

    Scenario: Any lesson is open
      Given the user has typed nothing yet
      When the user starts the lesson of "z"
      Then the lesson of "z" is shown

    Scenario: All passed
      Given every lesson of numbers is passed and "7" is to be repeated
      When the user opens the course of numbers
      Then the lesson of "7" is offered

  Rule: Capital letters in lessons

    Scenario: Capitals on
      Given the user turned capital letters on
      When lines of the step "words" of the lesson of "b" are made
      Then some of their words begin with a capital letter
      And the other words and the line of the first step hold small letters only
