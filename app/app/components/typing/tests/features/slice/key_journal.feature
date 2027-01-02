@key_journal @slice
Feature: Key journal

  Rule: Lines of a growing text

    Scenario: Recorded lines
      Given the user typed four lines of practice of mistakes
      When the practice ends
      Then the journal names the mistake and the step of each line and holds the keys of all four

    Scenario: No normal test
      Given the user finished only practice of mistakes today
      When the user opens the statistics of the day
      Then there is no normal test, and one practice under Practice

    Scenario: Recorded lesson
      Given the user started the mix of the home row
      When the user types in it
      Then the journal names that practice a lesson and the mix of the home row

    Scenario: Recorded layout
      Given the layout is Colemak
      And the user started the lesson of "t"
      When the user types in it
      Then the journal names Colemak with that lesson
