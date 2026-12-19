Feature: Resource pickup
  Scenario: Stepping onto a resource pile collects it
    Given a 16x16 square-tile map
    And player 1 has 0 of each resource
    And a cells pile of 100 on (3,3)
    When "Ash" moves onto (3,3)
    Then the pile is gone
    And player 1 stock for "cells" is 500

  Scenario: Walking over a pile keeps the hero moving the full path
    Given a 16x16 square-tile map
    And player 1 has 0 of each resource
    And a scrap pile of 10 on (1,0)
    And a scrap pile of 5 on (2,0)
    When "Ash" moves to (2,0)
    Then both piles are gone
    And "Ash" is at (2,0)
    And player 1 stock for "scrap" is 515
