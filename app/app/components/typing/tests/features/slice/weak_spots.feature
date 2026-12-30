@weak_spots @slice
Feature: Weak spots

  Rule: What is counted

    Scenario: Corrected mistake
      Given the user typed "r" 10 times, once wrong at first and then corrected
      When the test ends
      Then the letter "r" is right in 90 percent

    Scenario: Combination with one wrong letter
      Given the user typed "th" 5 times, once with a wrong "h"
      When the test ends
      Then the combination "th" is right in 80 percent

    Scenario: Unfinished test
      Given the user closed the page during a test with mistakes
      When the weak spots are counted
      Then that test changes nothing

  Rule: One slip is one mistake

    Scenario: Skipped letter
      Given the text holds "their"
      When the user leaves out "h" and types on until the end of the word
      Then only "h" counts as a mistake

  Rule: Time of a spot

    Scenario: Long pause
      Given the user typed "b" 300 milliseconds after the letter before it, each time but one
      When that one time the user waited 5 seconds
      Then the time of "b" is 300 milliseconds

  Rule: Enough samples

    Scenario: Too few samples in the report
      Given the user has typed one short test
      When its report is shown for all tests
      Then a kind without enough samples says that more tests are needed

  Rule: Weak spots

    Scenario: Known weak spots
      Given "r" is right in 80 percent, "b" in 90 percent and every other letter in 99 percent of many samples
      When the report for all tests is shown
      Then the weak letters are "r" and "b", in that order

    Scenario: New mistakes in a well known letter
      Given "n" was right in 99 percent of many samples, and in half of its samples of the last 3 days
      When the report for all tests is shown
      Then "n" is among the weak letters with the share of the last 3 days

    Scenario: Slow letter
      Given the user types "p" right but takes twice the average time for it
      When the report for all tests is shown
      Then "p" stands after the letters that are weak by mistakes

  Rule: Learned spot

    Scenario: Learned letter
      Given "r" was weak, and on the last 3 days the user typed it many times without a mistake
      When the weak letters are shown
      Then "r" is not among them and the next weak letter takes its place

  Rule: Report of one test

    Scenario: Only this test
      Given the report for all tests is shown after a second test
      When the user switches to this test
      Then only what was mistyped in this test is listed

  Rule: No doubled combinations

    Scenario: Overlapping combinations
      Given "th" and "the" are weak and "th" is worse
      When the report is shown
      Then "th" is listed and "the" is not

  Rule: Mixed up letters

    Scenario: Mixed up pair
      Given the user typed "i" for "e" 6 times and "s" for "r" 4 times
      When the report is shown
      Then it shows "e" typed as "i" 6 times, then "r" typed as "s" 4 times
