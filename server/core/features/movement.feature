Feature: Hero movement on the adventure map
  Scenario: Moving within movement points
    Given a 16x16 square-tile map
    And hero "Ash" of player 1 at (0,0) with 10 movement points
    When "Ash" moves to (2,0)
    Then "Ash" is at (2,0)
    And "Ash" has 8 movement points left

  Scenario: Move rejected when out of movement points
    Given a 16x16 square-tile map
    And hero "Ash" at (0,0) with 1 movement point
    When "Ash" tries to move to (2,0)
    Then the move is rejected with NotEnoughMovement
    And "Ash" is still at (0,0)

  Scenario: A diagonal destination is reached via orthogonal steps
    Given a 16x16 square-tile map
    And hero "Ash" at (0,0) with 10 movement points
    When "Ash" moves to (1,1)
    Then "Ash" walks (1,0) then (1,1)
    And "Ash" has 8 movement points left
