Feature: The ladder goes deeper (M29-T1)
  Five rungs per faction instead of three: a foundry or a pit for the fourth, an
  arsenal or a spire for the fifth, and the pools stock them like the rest.

  Scenario: Each faction owns one line, five levels deep
    Given a 36x36 square-tile map
    Then the settlers line is "riflemen, archers, wolves, sentinels, wardens"
    And the swarm line is "raiders, scavengers, ghouls, brutes, hive lords"

  Scenario: A foundry stocks the level-4 line
    Given a 36x36 square-tile map
    And player 1's town already has the buildings "village_hall, barracks, den, foundry"
    When the day rolls over 7 times
    Then the town of player 1 has 4 sentinels available

  Scenario: The arsenal needs the foundry
    Given a 36x36 square-tile map
    And player 1 has 5000 scrap and 5000 cells and 5000 components
    When player 1 tries to build the arsenal
    Then the build is rejected with MissingPrerequisite

  Scenario: Both top rungs cost the same
    Given a 36x36 square-tile map
    Then wardens cost 480 cells
    And hive lords cost 480 cells
