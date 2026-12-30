## ADDED Requirements

### Requirement: Kept keyboard

The trainer SHALL keep the keyboard and the layout with the other choices made on the page. Changing one choice SHALL
leave the others as they are. A kept value the trainer does not know SHALL count as not chosen.

#### Scenario: One choice leaves the others

- **GIVEN** Enter at the end of a line is on
- **WHEN** the user picks Dactyl 3×5
- **THEN** Enter at the end of a line is still on after a restart

#### Scenario: Choices of an older version

- **GIVEN** the file of page choices was written before keyboards could be chosen
- **WHEN** the user opens Statistics
- **THEN** the keyboard is standard with QWERTY and Enter at the end of a line is as it was

#### Scenario: Unknown keyboard in the file

- **GIVEN** the file of page choices names a keyboard the trainer does not know
- **WHEN** the user opens Statistics
- **THEN** the keyboard is standard and the other choices are kept
