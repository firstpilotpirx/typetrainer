@trainer_server @slice
Feature: Trainer server

  Rule: Closed to other computers by default

    Scenario: A foreign site calls the trainer
      Given the trainer is running
      When a page of another site sends a request to the trainer under a foreign host name
      Then the trainer refuses the request
