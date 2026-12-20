Feature: Terrain classes on the adventure map
  Clear costs 1 MP per step, rough costs 2, blocked tiles are unrouteable
  walls (issue #39). Placement is explicit in tests; the seeded map stays
  clear.

  Scenario: A rough tile costs two movement points per step
    Given a 16x16 square-tile map
    And a rough tile at (1,0)
    When "Ash" moves to (2,0)
    Then "Ash" is at (2,0)
    And "Ash" has 7 movement points left

  Scenario: A blocked tile cannot even be routed through
    Given a 16x16 square-tile map
    And a blocked tile at (1,0)
    When "Ash" moves to (2,0)
    Then the move is rejected
    And "Ash" is still at (0,0)

  Scenario: The weighted path prefers a clear corridor
    Given a 16x16 square-tile map
    And a rough tile at (1,0)
    And a rough tile at (2,0)
    When "Ash" moves to (2,1)
    Then "Ash" is at (2,1)
    And "Ash" walks (1,1) then (2,1)

  Scenario: The view carries the terrain for the client to color
    Given a 16x16 square-tile map
    And a rough tile at (1,0)
    And a blocked tile at (2,2)
    When the view for player 1 is built
    Then the view's terrain encodes 1 rough and 1 blocked tile
