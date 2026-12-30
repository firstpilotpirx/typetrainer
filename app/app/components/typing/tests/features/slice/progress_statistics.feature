@progress_statistics @slice
Feature: Progress statistics

  Background:
    Given today is Tuesday, 30 June 2026

  Rule: Statistics page

    Scenario: A new test counts at once
      Given the user looked at the statistics of the day after one test
      When the user finishes another test and opens the statistics again
      Then 2 are counted

    Scenario: No tests in the period
      Given the user typed nothing today
      When the user asks for the period "day"
      Then 0 are counted
      And there are no numbers, no points and no rows

    Scenario: Statistics cannot be loaded
      Given the trainer cannot read its journal
      When the user opens the statistics
      Then the trainer answers that the statistics could not be read

  Rule: Periods

    Scenario: Last 7 days
      Given tests were typed today, 6 days ago and 7 days ago
      When the user asks for the period "week"
      Then 2 are counted
      And the progress has a point for each day of "2026-06-24, 2026-06-30"

    Scenario: Test before midnight
      Given a test began at 23:59 yesterday and ended today
      When the user asks for the period "day"
      Then 0 are counted

  Rule: Tests and practice apart

    Scenario: Practice does not lower the tests
      Given the user typed tests at 40 words per minute and practice at 20
      When the user asks for the period "day"
      Then the speed of the period is 40

    Scenario: Practice alone
      Given the user typed 3 tests and 2 practices today
      When the user switches to practice
      Then 2 are counted
      And the speed of the period is 20

  Rule: Numbers of a period

    Scenario: Long and short test
      Given a test of 1 minute at 60 words per minute and one of 3 minutes at 40
      When the user asks for the period "day"
      Then the speed of the period is 45

    Scenario: Better than before
      Given the speed was 43 in the 30 days before and is 47 in the last 30 days
      When the user asks for the period "month"
      Then the speed of the period is 47
      And the speed before it is 43

    Scenario: Nothing before
      Given the user began to type this week
      When the user asks for the period "week"
      Then nothing is told about the week before

  Rule: Progress

    Scenario: Day without a test
      Given the user typed on Monday and Wednesday only
      When the user asks for the period "week"
      Then the progress has a point for each day of "2026-06-24, 2026-06-29"

    Scenario: All time of a new user
      Given the user has typed for 10 days
      When the user asks for the period "all"
      Then the progress has a point for each of the 10 days

  Rule: Tables of letters, combinations and words

    Scenario: Known accuracy and speed
      Given in the period "r" was right in 88 of 100 cases and took 300 milliseconds on average
      When the tables are shown
      Then "r" has 88 percent and 40 words per minute

    Scenario: Too few samples in the period
      Given the user typed "q" 3 times in the period
      When the tables are shown
      Then "q" is not among the letters

    Scenario: Nothing with enough samples
      Given no word was typed twice in the period
      When the tables are shown
      Then the table of words is empty

  Rule: Progress of one spot

    Scenario: One combination
      Given the statistics of the month are shown
      When the user picks "th"
      Then the numbers and the progress are those of "th"

    Scenario: Spot not typed in another period
      Given the progress of "th" is shown and "th" was not typed today
      When the user asks for "th" on the day
      Then there is nothing about "th" in this period
