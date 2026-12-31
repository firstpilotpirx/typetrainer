@mistake_practice @component
Feature: Mistake practice

  Rule: Endless text

    Scenario: Trainer stops during practice
      Given the user types in practice of six mistakes, and the last three had no line yet
      When the trainer stops and starts again during practice
      Then the next lines are of these three, and later ones follow from the lines typed before
      And the journal holds every key once
