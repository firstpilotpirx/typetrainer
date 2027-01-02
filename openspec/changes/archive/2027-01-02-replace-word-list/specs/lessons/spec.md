## MODIFIED Requirements

### Requirement: Courses

The trainer SHALL offer the courses letters, combinations, words, numbers and symbols, each in parts: letters by home,
top and bottom row and together; combinations by 2, 3, 4 and 5 letters. Each course SHALL show how many of its lessons
are passed.

#### Scenario: Course of letters

- **GIVEN** the user opens Courses
- **WHEN** the user chooses letters
- **THEN** the parts are the home row, the top row, the bottom row and all rows together
- **AND** each of the 26 letters has one lesson

#### Scenario: Course of combinations

- **GIVEN** the user opens Courses
- **WHEN** the user chooses combinations
- **THEN** the 48 most frequent combinations of 2, of 3, of 4 and of 5 letters have a lesson each

#### Scenario: Passed lessons of a course

- **GIVEN** the user passed 2 lessons of letters
- **WHEN** the user opens Courses
- **THEN** the course of letters shows 2 passed lessons of all it has
