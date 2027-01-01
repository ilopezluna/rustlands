Feature: The scenario has an objective (M28-T1)
  A match can name its goal and run on a clock. The goal is checked where it can
  be met; the clock is checked on every day roll and decided on the score.

  Scenario: Taking the named town wins
    Given a 36x36 square-tile map
    And the objective is to capture the town at (15,15)
    When player 1 captures the town at (15,15)
    Then player 1 has won
    And the win reads "you took the town"

  Scenario: A sandbox match has no objective
    Given a 36x36 square-tile map
    Then the view carries no objective

  Scenario: The clock runs out
    Given a 36x36 square-tile map
    And the day limit is 2 days
    When the day rolls over 2 times
    Then the win says it is out of time
    And the match names a winner

  Scenario: Slaying the enemy hero does not win a town scenario
    Given a 36x36 square-tile map
    And the objective is to capture the town at (15,15)
    And the day limit is 30 days
    When the aftermath slays "Bolt"
    Then the match names no winner
