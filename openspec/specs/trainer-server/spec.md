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

The page SHALL open on a new typing test. While the trainer does not answer, the page SHALL say so and how to start it.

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
