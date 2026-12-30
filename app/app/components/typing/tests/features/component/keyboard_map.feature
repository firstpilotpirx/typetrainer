@keyboard_map @component
Feature: Keyboard map

  Rule: Keyboards and layouts

    Scenario: Keyboard kept after a restart
      Given the user picked Dactyl 3×5 and Colemak
      When the trainer is started again and the page is opened
      Then the keyboard is Dactyl 3×5 with Colemak
