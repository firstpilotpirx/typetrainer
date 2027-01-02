@lessons @component
Feature: Lessons

  Rule: Mixes

    Scenario: Mix of the home row of Colemak
      Given the layout is Colemak
      And the user types a line of the mix of the home row with a journal in a folder
      When the trainer stops and starts again during practice
      Then the lines made from then on hold letters of "a r s t d h n e i o" only

  Rule: What is passed

    Scenario: Passed after a restart
      Given the layout is Dvorak
      And the user passed the lesson of "b" with a journal in a folder
      When the trainer is started again
      Then the lesson of "b" is passed in Dvorak and new in QWERTY

    Scenario: Letter typed before layouts were kept
      Given the journal of an older version holds a passed lesson of "f"
      When the user opens the course of letters
      Then the lesson of "f" is passed in QWERTY and new in Dvorak
