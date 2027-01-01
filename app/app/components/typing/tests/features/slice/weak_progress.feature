@weak_progress @slice
Feature: Weak progress

  Background:
    Given today is Tuesday, 30 June 2026

  Rule: Weak spots of a period

    Scenario: Weak before the period
      Given "b" became weak two months ago and is weak still
      When the weak letters of the month are shown
      Then "b" is among the weak letters

    Scenario: Learned before the period
      Given "r" was weak two months ago and was learned six weeks ago
      When the weak letters of the month are shown
      Then "r" is not shown

    Scenario: Practice counts
      Given "b" was weak and the user typed it without a mistake only in practice, on three days
      When the weak letters of the month are shown
      Then "b" is shown as learned

  Rule: Learned, new and weak

    Scenario: Counts of the month
      Given 9 letters were weak a month ago, 4 of them are not weak now, and one other became weak
      When the weak letters of the month are shown
      Then the letters show 6 weak, 4 learned and 1 new

    Scenario: First month of a new user
      Given the user began to type two weeks ago and 5 letters are weak
      When the weak letters of the month are shown
      Then the letters show 5 weak, 0 learned and 0 new

  Rule: Then and now

    Scenario: Better but weak
      Given "b" was right in 82 percent when the month began and is right in 91 percent on the last 3 days it was typed
      When the weak letters of the month are shown
      Then "b" shows 82 percent then, 91 percent now, and that it is "better"

    Scenario: Learned letter
      Given "r" was right in 88 percent when the month began and is right in 99 percent on the last 3 days it was typed
      When the weak letters of the month are shown
      Then "r" shows 88 percent then, 99 percent now, and that it is "learned"

    Scenario: Order
      Given the letters "b" and "q" are weak, "q" the more, and "r" was learned in the month
      When the weak letters of the month are shown
      Then the weak ones come first, the smallest share now first, and the learned one after them

  Rule: Long lists of weak spots

    Scenario: More weak spots than fit
      Given 250 combinations were weak in the year
      When the weak combinations of the year are shown
      Then the first 200 are listed and the list says that there are 250

  Rule: Number of weak spots over time

    Scenario: Fewer from week to week
      Given 9 letters were weak in the first days of the month and 6 are now
      When the weak letters of the month are shown
      Then the line goes from 9 to 6

  Rule: Progress of one weak spot

    Scenario: One letter
      Given the weak letters of the month with "b" are shown
      When the user clicks "b"
      Then the line shows the share of right "b" over the month, tests and practice together

  Rule: Nothing weak

    Scenario: No weak words
      Given the user typed many words right and none was weak in the week
      When the weak words of the week are shown
      Then no word was weak in this period, though words were judged

    Scenario: New user
      Given the user typed one short test
      When the weak letters of the month are shown
      Then there are too few samples of every kind
