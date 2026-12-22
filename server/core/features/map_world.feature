Feature: The adventure map is a 36x36 world

  Scenario: The view carries the map dimensions
    Given a 36x36 square-tile map
    When the view for player 1 is built
    Then the view reports a 36x36 map

  Scenario: The home region keeps its pinned anchors
    Given a 36x36 square-tile map
    When the view for player 1 is built
    Then player 1's town stands at (0,0) and player 2's at (15,15)

  Scenario: The wilds are deterministic per seed
    Given a 36x36 square-tile map
    When the wilds are seeded with 7
    Then a match seeded with 7 has the same terrain
    And a match seeded with 8 has different terrain

  Scenario: The grid edge moved outward
    Given a 36x36 square-tile map
    When a blocked tile is attempted at (36,5)
    Then the placement is rejected with OutOfBounds

  Scenario: The wilds leave a corridor to the far corner
    Given a 36x36 square-tile map
    And hero "Ash" of player 1 at (16,16) with 40000 movement points
    When the wilds are seeded with 7
    Then "Ash" reaches (35,35) through the wilds
