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

  @macos
  Rule: Permanent run

    Scenario: Turned on
      Given the permanent run is off and no trainer runs
      When the user turns the permanent run on
      Then the command prints the version and the link, and ends
      And the page opens at that link

    Scenario: After a crash
      Given the permanent run is on
      When the running trainer crashes
      Then the trainer answers at the same link again, with no command of the user

    Scenario: Turned off
      Given the permanent run is on
      And a test was typed
      When the user turns it off
      Then nothing answers at the link and the trainer does not come back
      And the journal and the settings stay as they are

    Scenario: A trainer started by hand runs
      Given the permanent run is off and a trainer started by hand runs
      When the user turns the permanent run on
      Then the command fails and says to stop that trainer first

    Scenario: Changed settings
      Given the permanent run is on and the user changed the port in the settings
      When the user turns the permanent run on again
      Then the trainer answers at the new link

  @macos
  Rule: Replacement after a release

    Scenario: New version released
      Given the permanent run is on
      When a new version is released
      Then the trainer answers at the same link with the new version

    Scenario: Released while the permanent run is off
      Given the permanent run is off
      When a new version is released
      Then the release succeeds
      And no trainer starts

    Scenario: Work on a branch
      Given the permanent run is on
      When unreleased code is started on another port
      Then the running trainer keeps its version and its port

  @macos
  Rule: State of the permanent run

    Scenario: On
      Given the permanent run is on
      When the user asks for its state
      Then the command prints the version and the link

    Scenario: Off
      Given the permanent run is off
      When the user asks for its state
      Then the command says so and how to turn it on
