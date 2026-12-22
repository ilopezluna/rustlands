Feature: Asynchronous turns
  Scenario: Ending the turn passes it on
    Given a 36x36 square-tile map
    And it is player 1's turn
    When player 1 ends their turn
    Then player 2 becomes the current player

  Scenario: A new cycle is a new day
    Given a 36x36 square-tile map
    And both heroes spent their movement points
    And it is player 2's turn
    When player 2 ends their turn
    Then player 1 becomes the current player
    And every hero's movement points are reset

  Scenario: Eliminated players skip their turn
    Given a 36x36 square-tile map
    And player 2 is eliminated
    When player 1 ends their turn
    Then player 1 becomes the current player again
