Feature: Terrain classes on the adventure map
  Clear costs 100 points per step, rough 125, a road 75; blocked tiles are
  unrouteable walls (issue #39, M13-T2). Placement is explicit in tests; the
  seeded map stays clear.

  Scenario: A rough tile costs 125 points per step
    Given a 36x36 square-tile map
    And a rough tile at (1,0)
    When "Ash" moves to (1,0)
    Then "Ash" is at (1,0)
    And "Ash" has 1435 movement points left

  Scenario: A road tile costs 75 points per step
    Given a 36x36 square-tile map
    And a road tile at (1,0)
    When "Ash" moves to (1,0)
    Then "Ash" is at (1,0)
    And "Ash" has 1485 movement points left

  Scenario: A blocked tile is unrouteable as a stop
    Given a 36x36 square-tile map
    And a blocked tile at (1,0)
    When "Ash" moves to (1,0)
    Then the move is rejected
    And "Ash" is still at (0,0)

  Scenario: The weighted path dodges the expensive tiles
    Given a 36x36 square-tile map
    And a rough tile at (1,0)
    And a rough tile at (2,0)
    When "Ash" moves to (2,1)
    Then "Ash" is at (2,1)
    And "Ash" has 1319 movement points left

  Scenario: The view carries the terrain for the client to color
    Given a 36x36 square-tile map
    And a rough tile at (1,0)
    And a blocked tile at (2,2)
    When the view for player 1 is built
    Then the view's terrain encodes 1 rough and 1 blocked tile
