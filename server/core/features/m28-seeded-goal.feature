Feature: The standard scenario has a goal (M28-T2)
  Every seeded match is a scenario: the enemy town is the prize and the clock is
  a month, so a game has a shape even before anyone fights.

  Scenario: The seeded match names its goal
    Given a 36x36 square-tile map
    When the standard seed is placed
    Then the objective reads "take the enemy town"
    And the day limit is 30

  Scenario: The clock counts down in the snapshot
    Given a 36x36 square-tile map
    When the standard seed is placed
    Then the view carries 29 days left

  Scenario: Taking the seeded town wins it
    Given a 36x36 square-tile map
    When the standard seed is placed
    And player 1 captures the town at (15,15)
    Then player 1 has won
    And the win reads "you took the town"
