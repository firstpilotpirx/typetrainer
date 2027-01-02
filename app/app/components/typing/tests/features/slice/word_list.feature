@word_list @slice
Feature: Word list

  Rule: Real frequent words

    Scenario: Built-in words
      Given the settings name no word list
      When the user starts a test
      Then every word of the test is in the built-in list

    Scenario: Words of today and terms
      Given the settings name no word list
      When the user starts a lesson of the words "internet", "compiler" and "torque"
      Then the lesson trains these three words

  Rule: Varied words

    Scenario: Recent words are avoided
      Given a word list of 400 words
      And the user typed 100 of them in the last 10 tests
      When a new test starts
      Then none of these words is in it
      And no word of the test repeats

    Scenario: Too few other words
      Given a word list of 320 words
      And the user typed 100 of them in the last 10 tests
      When a new test starts
      Then every other word is in it
      And no word of the test repeats
