@trainer_server @slice
Feature: Trainer server

  Rule: Closed to other computers by default

    Scenario: A foreign site calls the trainer
      Given the trainer is running
      When a page of another site sends a request to the trainer under a foreign host name
      Then the trainer refuses the request

  Rule: Permanent run

    Scenario: Turned on
      Given the permanent run is off and no trainer runs
      When the user turns the permanent run on
      Then the command prints the version and the link, and ends
      And the page opens at that link

    Scenario: Turned off
      Given the permanent run is on
      When the user turns it off
      Then nothing answers at the link and the trainer does not come back
      And the settings stay as they are

    Scenario: A trainer started by hand runs
      Given the permanent run is off and a trainer started by hand runs
      When the user turns the permanent run on
      Then the command fails and says to stop that trainer first

    Scenario: Another program holds the port at turning on
      Given another program uses the trainer's port
      When the user turns the permanent run on
      Then the command fails, names the busy port and says how to choose another one
      And the permanent run stays off

    Scenario: Changed settings
      Given the permanent run is on and the user changed the port in the settings
      When the user turns the permanent run on again
      Then the trainer answers at the new link

    Scenario: Another system
      Given a computer without macOS
      When the user turns the permanent run on
      Then the command fails and says that the permanent run needs macOS

  Rule: Replacement after a release

    Scenario: New version released
      Given the permanent run is on with an older version
      When a new version is released
      Then the trainer answers at the same link with the new version

    Scenario: Released while the user types
      Given the permanent run is on and a test is under way
      When a new version is released
      Then the older version runs until the typing is over, and then the new one

    Scenario: New version does not start
      Given the permanent run is on
      When a version is released that does not start
      Then the previous version answers at the same link
      And the reason is kept for the state of the permanent run

    Scenario: Released while the permanent run is off
      Given the permanent run is off
      When a new version is released
      Then the release succeeds
      And no trainer starts

  Rule: State of the permanent run

    Scenario: On
      Given the permanent run is on
      When the user asks for its state
      Then the command prints the version and the link

    Scenario: Off
      Given the permanent run is off
      When the user asks for its state
      Then the command says so and how to turn it on

    Scenario: After a failed update
      Given the last update failed and the previous version runs
      When the user asks for the state
      Then the command prints the running version, the version that failed, when and why

    Scenario: After a later update that worked
      Given an update failed and a later one worked
      When the user asks for the state
      Then the command prints no failed update

    Scenario: On but silent
      Given the permanent run is on and the trainer does not answer
      When the user asks for its state
      Then the command says that it does not answer, prints the last lines the trainer wrote and ends with an error
