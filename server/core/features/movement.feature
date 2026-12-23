Feature: Hero movement on the adventure map
  The HoMM3 point scale (M13-T2): a clear tile costs 100 points, rough 125, a
  road 75, a diagonal 141% of its destination, and heroes move to any of eight
  neighbours without cutting corners.

  Scenario: Two clear tiles cost two hundred points
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 at (0,0) with 1500 movement points
    When "Ash" moves to (2,0)
    Then "Ash" is at (2,0)
    And "Ash" has 1300 movement points left

  Scenario: Move rejected when out of movement points
    Given a 36x36 square-tile map
    And hero "Ash" at (0,0) with 150 movement points
    When "Ash" tries to move to (2,0)
    Then the move is rejected with NotEnoughMovement
    And "Ash" is still at (0,0)

  Scenario: A diagonal is one step of 141 points
    Given a 36x36 square-tile map
    And hero "Ash" at (0,0) with 1500 movement points
    When "Ash" moves to (1,1)
    Then "Ash" walks a single step to (1,1)
    And "Ash" has 1359 movement points left

  Scenario: A diagonal may not squeeze between two blocked tiles
    Given a 36x36 square-tile map
    And a blocked tile at (1,0)
    And a blocked tile at (0,1)
    When "Ash" tries to move to (1,1)
    Then the move is rejected with NoPath
    And "Ash" is still at (0,0)

  Scenario: A hero with a hundred points cannot afford a diagonal
    Given a 36x36 square-tile map
    And hero "Ash" at (0,0) with 100 movement points
    When "Ash" tries to move to (1,1)
    Then the move is rejected with NotEnoughMovement

  Scenario: The slowest stack sets the daily pace
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen"
    Then "Ash"'s daily allowance is 1560

  Scenario: Adding a slow stack lowers the pace
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 2 ghouls"
    Then "Ash"'s daily allowance is 1430

  Scenario: The day rollover refills the allowance
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 with army "10 riflemen; 2 ghouls"
    And "Ash" has spent all their movement points
    When player 1 ends their turn
    And player 2 ends their turn
    Then "Ash" has 1430 movement points left
