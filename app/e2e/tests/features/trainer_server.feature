@trainer_server @e2e
Feature: Trainer server

  Rule: Start with one command

    Scenario: First start
      Given the trainer is not running
      When the user starts the trainer
      Then the trainer prints the link of its page
      And the page opens at that link

  Rule: One running trainer

    Scenario: Second start
      Given the trainer is running
      When the user starts the trainer again
      Then the second start prints the link of the running trainer and ends with success

    Scenario: Another program holds the port
      Given another program uses the trainer's port
      When the user starts the trainer
      Then the start fails and names the busy port
      And it says how to choose another port

  Rule: Closed to other computers by default

    Scenario: Default
      Given the settings do not open the page to the network
      And the trainer is running
      When another device of the local network opens the page
      Then the device gets no answer

    Scenario: Opened to the network
      Given the settings open the page to the local network
      When the user starts the trainer
      Then the trainer also prints the link for other devices
      And the page opens at the link for other devices

    Scenario: A foreign site calls the trainer
      Given the trainer is running
      When a page of another site sends a request to the trainer under a foreign host name
      Then the trainer refuses the request

  Rule: Clean stop

    Scenario: Interrupt
      Given the trainer is running
      And the page is open
      When the user interrupts the trainer
      Then the trainer ends with success
      And a new start works at once
