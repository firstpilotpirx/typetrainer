# trainer-server Specification

## Purpose

Start the trainer with one command, serve its page to the browser of this computer, and keep other computers and
foreign sites out unless the user lets them in.

## Requirements

### Requirement: Start with one command

The trainer SHALL start with one command, serve its page from this computer and print the page's link. It SHALL need
no other program at run time.

#### Scenario: First start

- **GIVEN** the trainer is not running
- **WHEN** the user starts the trainer
- **THEN** the trainer prints the link of its page
- **AND** the page opens at that link

#### Scenario: No network

- **GIVEN** the computer has no network connection
- **WHEN** the user opens the page of the running trainer
- **THEN** the page is shown complete, with nothing loaded from another host

### Requirement: Trainer page

The page SHALL open on a new typing test, unless it loaded itself again for a new version. While the trainer does not
answer, the page SHALL say so and how to start it.

#### Scenario: Page opened

- **GIVEN** the trainer is running
- **WHEN** the user opens the page
- **THEN** the page shows a new typing test

#### Scenario: The trainer stopped while the page is open

- **GIVEN** the page is open
- **WHEN** the trainer stops
- **THEN** the page says that the trainer does not answer and how to start it

#### Scenario: The trainer is back

- **GIVEN** the page says that the trainer does not answer
- **WHEN** the trainer starts again
- **THEN** the message goes away, without a reload by the user

### Requirement: One running trainer

A second start SHALL reuse the trainer that already runs instead of failing.

#### Scenario: Second start

- **GIVEN** the trainer is running
- **WHEN** the user starts the trainer again
- **THEN** the second start prints the link of the running trainer and ends with success

#### Scenario: Another program holds the port

- **GIVEN** another program uses the trainer's port
- **WHEN** the user starts the trainer
- **THEN** the start fails, names the busy port and says how to choose another one

### Requirement: Closed to other computers by default

The page SHALL open only on this computer unless the settings open it to the local network.

#### Scenario: Default

- **GIVEN** the settings do not open the page to the network
- **WHEN** another device of the local network opens the page
- **THEN** the device gets no answer

#### Scenario: Opened to the network

- **GIVEN** the settings open the page to the local network
- **WHEN** the user starts the trainer
- **THEN** the trainer also prints the link for other devices

#### Scenario: A foreign site calls the trainer

- **GIVEN** the trainer is running
- **WHEN** a page of another site sends a request to the trainer under a foreign host name
- **THEN** the trainer refuses the request

### Requirement: Clean stop

The trainer SHALL stop when the user interrupts it and SHALL free its port.

#### Scenario: Interrupt

- **GIVEN** the trainer is running
- **WHEN** the user interrupts it
- **THEN** it ends with success and a new start works at once

### Requirement: Permanent run

On macOS the user SHALL be able to turn on a permanent run with one command and turn it off with another. While it is on,
the trainer SHALL answer at its usual link without an open terminal, SHALL start by itself after a login and SHALL start
again after a crash.

#### Scenario: Turned on

- **GIVEN** the permanent run is off and no trainer runs
- **WHEN** the user turns the permanent run on
- **THEN** the command prints the version and the link, and ends
- **AND** the page opens at that link

#### Scenario: After a login

- **GIVEN** the permanent run is on
- **WHEN** the user logs in after a restart of the computer
- **THEN** the page opens at the usual link, with no command of the user

#### Scenario: After a crash

- **GIVEN** the permanent run is on
- **WHEN** the running trainer crashes
- **THEN** the trainer answers at the same link again, with no command of the user

#### Scenario: Turned off

- **GIVEN** the permanent run is on
- **WHEN** the user turns it off
- **THEN** nothing answers at the link and the trainer does not come back
- **AND** the journal and the settings stay as they are

#### Scenario: A trainer started by hand runs

- **GIVEN** the permanent run is off and a trainer started by hand runs
- **WHEN** the user turns the permanent run on
- **THEN** the command fails and says to stop that trainer first

#### Scenario: Another program holds the port at turning on

- **GIVEN** another program uses the trainer's port
- **WHEN** the user turns the permanent run on
- **THEN** the command fails, names the busy port and says how to choose another one
- **AND** the permanent run stays off

#### Scenario: Changed settings

- **GIVEN** the permanent run is on and the user changed the port in the settings
- **WHEN** the user turns the permanent run on again
- **THEN** the trainer answers at the new link

#### Scenario: Another system

- **GIVEN** a computer without macOS
- **WHEN** the user turns the permanent run on
- **THEN** the command fails and says that the permanent run needs macOS

### Requirement: Replacement after a release

After a release on this computer the permanent run SHALL move to the released version at the same link, with no action of
the user. It SHALL wait for the end of a test under way, at most 10 minutes. A version that does not answer after its
start SHALL be replaced by the previous one.

#### Scenario: New version released

- **GIVEN** the permanent run is on with an older version
- **WHEN** a new version is released
- **THEN** the trainer answers at the same link with the new version

#### Scenario: Released while the user types

- **GIVEN** the permanent run is on and a test is under way
- **WHEN** a new version is released
- **THEN** the older version runs until the typing is over, and then the new one

#### Scenario: New version does not start

- **GIVEN** the permanent run is on
- **WHEN** a version is released that does not start
- **THEN** the previous version answers at the same link
- **AND** the reason is kept for the state of the permanent run

#### Scenario: Released while the permanent run is off

- **GIVEN** the permanent run is off
- **WHEN** a new version is released
- **THEN** the release succeeds and no trainer starts

#### Scenario: Work on a branch

- **GIVEN** the permanent run is on
- **WHEN** unreleased code is built, tested and started on another port
- **THEN** the running trainer keeps its version and its port

### Requirement: State of the permanent run

One command SHALL show whether the permanent run is on, its version, its link and the last failed update with its reason.
It SHALL change nothing.

#### Scenario: On

- **GIVEN** the permanent run is on
- **WHEN** the user asks for its state
- **THEN** the command prints the version and the link

#### Scenario: Off

- **GIVEN** the permanent run is off
- **WHEN** the user asks for its state
- **THEN** the command says so and how to turn it on

#### Scenario: After a failed update

- **GIVEN** the last update failed and the previous version runs
- **WHEN** the user asks for the state
- **THEN** the command prints the running version, the version that failed, when and why

#### Scenario: After a later update that worked

- **GIVEN** an update failed and a later one worked
- **WHEN** the user asks for the state
- **THEN** the command prints no failed update

#### Scenario: On but silent

- **GIVEN** the permanent run is on and the trainer does not answer
- **WHEN** the user asks for its state
- **THEN** the command says that it does not answer, prints the last lines the trainer wrote and ends with an error

### Requirement: Open page follows the version

An open page SHALL load itself again when another version of the trainer answers, and SHALL open at the same place with
the lesson or practice, the lengths and the other choices the user made on it. It SHALL wait while a test is under way, while typed keys are not yet with the trainer, and while
results are shown that the user touched in the last minute.

#### Scenario: Nothing under way

- **GIVEN** the page is open and no test is under way
- **WHEN** a new version of the trainer answers
- **THEN** the page loads the new version by itself

#### Scenario: Same place after the reload

- **GIVEN** the page shows a place of the menu, or a lesson, practice or test that is not begun
- **WHEN** the page loads the new version
- **THEN** it shows the same place, lesson or practice, with the length the user chose
- **AND** the course, the capital letters, the kind in Repeat and the period, kind and number in Statistics are as chosen

#### Scenario: Test under way

- **GIVEN** the user types a test
- **WHEN** a new version of the trainer answers
- **THEN** the test goes on to its results, with every key counted
- **AND** the page loads the new version only after that

#### Scenario: Results on the screen

- **GIVEN** the results of a test are shown and the new version answers
- **WHEN** the user leaves the results, or touches nothing for a minute
- **THEN** the page loads the new version

#### Scenario: Same version again

- **GIVEN** the page is open
- **WHEN** the trainer stops and the same version starts again
- **THEN** the page does not load itself again
